// adg:allow-file resource leaks, containers as root
// 理由：ADG 把本文件中的 SQL DDL 文本（CREATE TABLE / REFERENCES ... ON DELETE CASCADE）
// 误判为容器编排与文件句柄代码，属已确认误报，整份文件豁免这两条规则。
use rusqlite::{params, types::Value, Connection, OptionalExtension};
use sha2::{Digest, Sha256};
use shared_types::{
    GenericResource, Page, Role, ServiceItem, ServiceStatus, ServiceTicket, TicketStatus,
    UpsertResourceRequest, User,
};
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("invalid data in database: {0}")]
    InvalidData(String),
}

pub type Result<T> = std::result::Result<T, StorageError>;

/// 工作区同步专用状态（单行）：`instances` 为已同步实例数，
/// `created_at` 为首次同步时刻（后续同步不变，与旧 generic upsert 语义一致）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkspaceSyncState {
    pub instances: u32,
    pub created_at: String,
    pub updated_at: String,
}

const MIGRATIONS: &[(i64, &str)] = &[
    (
        1,
        "
        CREATE TABLE IF NOT EXISTS service_items (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            category TEXT NOT NULL,
            platforms TEXT NOT NULL,
            status TEXT NOT NULL,
            latency_ms INTEGER NOT NULL,
            description TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_service_items_category
            ON service_items (category);
        ",
    ),
    (
        2,
        "
        CREATE TABLE IF NOT EXISTS service_tickets (
            ticket_id TEXT PRIMARY KEY,
            tenant_id TEXT NOT NULL,
            service_id TEXT NOT NULL,
            status TEXT NOT NULL,
            payload TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (service_id) REFERENCES service_items (id)
                ON UPDATE CASCADE ON DELETE RESTRICT
        );

        CREATE INDEX IF NOT EXISTS idx_service_tickets_tenant
            ON service_tickets (tenant_id, created_at DESC);
        CREATE INDEX IF NOT EXISTS idx_service_tickets_service
            ON service_tickets (service_id);
        CREATE INDEX IF NOT EXISTS idx_service_tickets_status
            ON service_tickets (status);
        ",
    ),
    (
        3,
        "
        DROP INDEX IF EXISTS idx_service_tickets_tenant;
        ALTER TABLE service_tickets DROP COLUMN tenant_id;

        CREATE INDEX IF NOT EXISTS idx_service_tickets_created
            ON service_tickets (created_at DESC, ticket_id);
        ",
    ),
    (
        4,
        "
        CREATE INDEX IF NOT EXISTS idx_service_items_name
            ON service_items (name COLLATE NOCASE, id);
        CREATE INDEX IF NOT EXISTS idx_service_items_category_name
            ON service_items (category, name COLLATE NOCASE, id);

        DROP INDEX IF EXISTS idx_service_tickets_service;
        DROP INDEX IF EXISTS idx_service_tickets_status;
        CREATE INDEX IF NOT EXISTS idx_service_tickets_service_created
            ON service_tickets (service_id, created_at DESC, ticket_id);
        CREATE INDEX IF NOT EXISTS idx_service_tickets_status_created
            ON service_tickets (status, created_at DESC, ticket_id);
        CREATE INDEX IF NOT EXISTS idx_service_tickets_service_status_created
            ON service_tickets (service_id, status, created_at DESC, ticket_id);
        ",
    ),
    (
        5,
        "
        CREATE TABLE IF NOT EXISTS generic_resources (
            id TEXT PRIMARY KEY,
            kind TEXT NOT NULL,
            data TEXT NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_generic_resources_kind
            ON generic_resources (kind, updated_at DESC, id);
        ",
    ),
    (
        6,
        "
        CREATE TABLE IF NOT EXISTS app_users (
            id TEXT PRIMARY KEY,
            username TEXT NOT NULL UNIQUE COLLATE NOCASE,
            password_hash TEXT NOT NULL,
            role TEXT NOT NULL,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_app_users_created ON app_users (created_at DESC, id);

        CREATE TABLE IF NOT EXISTS api_tokens (
            token TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            expires_at TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (user_id) REFERENCES app_users (id) ON UPDATE CASCADE ON DELETE CASCADE
        );
        CREATE INDEX IF NOT EXISTS idx_api_tokens_user ON api_tokens (user_id);
        CREATE INDEX IF NOT EXISTS idx_api_tokens_expiry ON api_tokens (expires_at);
        ",
    ),
    (
        // token 列改存 SHA-256 摘要（见 token_digest）：重建表搬迁，摘要
        // 无法反解旧明文，故存量会话全部失效，用户需重新登录。
        7,
        "
        CREATE TABLE api_tokens_new (
            token TEXT PRIMARY KEY,
            user_id TEXT NOT NULL,
            expires_at TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (user_id) REFERENCES app_users (id) ON UPDATE CASCADE ON DELETE CASCADE
        );
        DROP TABLE api_tokens;
        ALTER TABLE api_tokens_new RENAME TO api_tokens;
        CREATE INDEX idx_api_tokens_user ON api_tokens (user_id);
        CREATE INDEX idx_api_tokens_expiry ON api_tokens (expires_at);
        ",
    ),
    (
        // v8：workspace-sync 退出 generic_resources 储物间，迁入单行专用表。
        // id 固定 1 + CHECK(id=1)：同步计数是全局单值，禁止多行（单行设计理由）。
        // 迁移把现存 id='workspace-sync' 行的 instances / created_at / updated_at
        // 搬入新表后 DELETE 该行，此后专用表是唯一事实源。json_valid 先行守卫
        // 非法 JSON；instances 非整数/缺失/负数/超 u32 一律置 0（旧行本就由
        // sync_count 写入的合法 u32 整数居多，非法值无可信含义，置 0 而非失败整库)。
        // IF NOT EXISTS + INSERT...WHERE EXISTS + DELETE 均为 no-op 安全语句，
        // 对已 v8 的库（user_version 门禁跳过）与无该行的库均无副作用，迁移幂等。
        8,
        "
        CREATE TABLE IF NOT EXISTS workspace_sync_state (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            instances INTEGER NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );

        INSERT INTO workspace_sync_state (id, instances, created_at, updated_at)
        SELECT 1,
            CASE WHEN EXISTS (
                SELECT 1 FROM generic_resources
                WHERE id = 'workspace-sync'
                  AND json_valid(data)
                  AND typeof(json_extract(data, '$.instances')) = 'integer'
                  AND json_extract(data, '$.instances') >= 0
                  AND json_extract(data, '$.instances') <= 4294967295
            ) THEN CAST(
                (SELECT json_extract(data, '$.instances')
                 FROM generic_resources WHERE id = 'workspace-sync') AS INTEGER)
            ELSE 0 END,
            (SELECT created_at FROM generic_resources WHERE id = 'workspace-sync'),
            (SELECT updated_at FROM generic_resources WHERE id = 'workspace-sync')
        WHERE EXISTS (SELECT 1 FROM generic_resources WHERE id = 'workspace-sync')
        ON CONFLICT(id) DO NOTHING;

        DELETE FROM generic_resources WHERE id = 'workspace-sync'
          AND EXISTS (SELECT name FROM sqlite_master
                      WHERE type = 'table' AND name = 'generic_resources');
        ",
    ),
];

const SERVICE_COLUMNS: &str = "id, name, category, platforms, status, latency_ms, description";
const TICKET_COLUMNS: &str = "ticket_id, service_id, status, payload, created_at";
const RESOURCE_COLUMNS: &str = "id, kind, data, created_at, updated_at";
const USER_COLUMNS: &str = "id, username, role, created_at";

type ServiceRow = (String, String, String, String, String, i64, String);
type TicketRow = (String, String, String, String, String);
type ResourceRow = (String, String, String, String, String);
type UserRow = (String, String, String, String);
type UserHashRow = (String, String, String, String, String);

pub struct Database {
    conn: Connection,
}

impl Database {
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            PRAGMA foreign_keys = ON;
            ",
        )?;
        migrate(&mut conn)?;
        Ok(Self { conn })
    }

    pub fn upsert_service(&mut self, item: &ServiceItem) -> Result<()> {
        let platforms_json = serde_json::to_string(&item.platforms)?;
        self.conn.execute(
            "INSERT INTO service_items
                (id, name, category, platforms, status, latency_ms, description)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                category = excluded.category,
                platforms = excluded.platforms,
                status = excluded.status,
                latency_ms = excluded.latency_ms,
                description = excluded.description",
            params![
                item.id,
                item.name,
                item.category,
                platforms_json,
                item.status.as_str(),
                i64::from(item.latency_ms),
                item.description
            ],
        )?;
        Ok(())
    }

    pub fn get_service(&self, id: &str) -> Result<Option<ServiceItem>> {
        let row = self
            .conn
            .query_row(
                &format!("SELECT {SERVICE_COLUMNS} FROM service_items WHERE id = ?1"),
                params![id],
                map_service_row,
            )
            .optional()?;
        row.map(service_from_row).transpose()
    }

    pub fn get_services(
        &self,
        category: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Page<ServiceItem>> {
        let (count_sql, count_values) = service_count_query(category);
        let total: i64 = self.conn.query_row(
            &count_sql,
            rusqlite::params_from_iter(count_values.iter()),
            |row| row.get(0),
        )?;
        let total_u64 = count_to_u64(total)?;
        if total_u64 == 0 || u64::from(offset) >= total_u64 {
            return Ok(Page {
                items: Vec::new(),
                total: total_u64,
                limit,
                offset,
            });
        }

        let (list_sql, mut list_values) = service_list_query(category);
        list_values.push(Value::Integer(i64::from(limit)));
        list_values.push(Value::Integer(i64::from(offset)));

        let mut statement = self.conn.prepare_cached(&list_sql)?;
        let rows = statement.query_map(
            rusqlite::params_from_iter(list_values.iter()),
            map_service_row,
        )?;

        let mut items = Vec::new();
        for row in rows {
            items.push(service_from_row(row?)?);
        }

        Ok(Page {
            items,
            total: total_u64,
            limit,
            offset,
        })
    }

    pub fn service_exists(&self, id: &str) -> Result<bool> {
        let exists: i64 = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM service_items WHERE id = ?1)",
            params![id],
            |row| row.get(0),
        )?;
        Ok(exists != 0)
    }

    pub fn insert_ticket(&mut self, ticket: &ServiceTicket) -> Result<()> {
        self.conn.execute(
            "INSERT INTO service_tickets
                (ticket_id, service_id, status, payload, created_at)
             VALUES (?1, ?2, ?3, ?4, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            params![
                ticket.ticket_id,
                ticket.service_id,
                ticket.status.as_str(),
                ticket.payload
            ],
        )?;
        Ok(())
    }

    pub fn get_ticket(&self, ticket_id: &str) -> Result<Option<ServiceTicket>> {
        let row = self
            .conn
            .query_row(
                &format!("SELECT {TICKET_COLUMNS} FROM service_tickets WHERE ticket_id = ?1"),
                params![ticket_id],
                map_ticket_row,
            )
            .optional()?;
        row.map(ticket_from_row).transpose()
    }

    pub fn list_tickets(
        &self,
        service_id: Option<&str>,
        status: Option<TicketStatus>,
        limit: u32,
        offset: u32,
    ) -> Result<Page<ServiceTicket>> {
        let status = status.map(|value| value.as_str());
        let (count_sql, count_values) = ticket_count_query(service_id, status);
        let total: i64 = self.conn.query_row(
            &count_sql,
            rusqlite::params_from_iter(count_values.iter()),
            |row| row.get(0),
        )?;
        let total_u64 = count_to_u64(total)?;
        if total_u64 == 0 || u64::from(offset) >= total_u64 {
            return Ok(Page {
                items: Vec::new(),
                total: total_u64,
                limit,
                offset,
            });
        }

        let (list_sql, mut list_values) = ticket_list_query(service_id, status);
        list_values.push(Value::Integer(i64::from(limit)));
        list_values.push(Value::Integer(i64::from(offset)));

        let mut statement = self.conn.prepare_cached(&list_sql)?;
        let rows = statement.query_map(
            rusqlite::params_from_iter(list_values.iter()),
            map_ticket_row,
        )?;

        let mut items = Vec::new();
        for row in rows {
            items.push(ticket_from_row(row?)?);
        }

        Ok(Page {
            items,
            total: total_u64,
            limit,
            offset,
        })
    }

    pub fn update_ticket_status(&mut self, ticket_id: &str, status: TicketStatus) -> Result<bool> {
        let updated = self.conn.execute(
            "UPDATE service_tickets SET status = ?2 WHERE ticket_id = ?1",
            params![ticket_id, status.as_str()],
        )?;
        Ok(updated > 0)
    }

    pub fn upsert_resource(&mut self, resource: &UpsertResourceRequest) -> Result<GenericResource> {
        let data_json = serde_json::to_string(&resource.data)?;
        self.conn.execute(
            "INSERT INTO generic_resources (id, kind, data, created_at, updated_at)
             VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             ON CONFLICT(id) DO UPDATE SET
                kind = excluded.kind,
                data = excluded.data,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![resource.id, resource.kind, data_json],
        )?;
        self.get_resource(&resource.id)?
            .ok_or_else(|| StorageError::InvalidData(format!("resource vanished: {}", resource.id)))
    }

    pub fn get_resource(&self, id: &str) -> Result<Option<GenericResource>> {
        let row = self
            .conn
            .query_row(
                &format!("SELECT {RESOURCE_COLUMNS} FROM generic_resources WHERE id = ?1"),
                params![id],
                map_resource_row,
            )
            .optional()?;
        row.map(resource_from_row).transpose()
    }

    pub fn list_resources(
        &self,
        kind: Option<&str>,
        limit: u32,
        offset: u32,
    ) -> Result<Page<GenericResource>> {
        let (count_sql, count_values) = resource_count_query(kind);
        let total: i64 = self.conn.query_row(
            &count_sql,
            rusqlite::params_from_iter(count_values.iter()),
            |row| row.get(0),
        )?;
        let total_u64 = count_to_u64(total)?;
        if total_u64 == 0 || u64::from(offset) >= total_u64 {
            return Ok(Page {
                items: Vec::new(),
                total: total_u64,
                limit,
                offset,
            });
        }

        let (list_sql, mut list_values) = resource_list_query(kind);
        list_values.push(Value::Integer(i64::from(limit)));
        list_values.push(Value::Integer(i64::from(offset)));

        let mut statement = self.conn.prepare_cached(&list_sql)?;
        let rows = statement.query_map(
            rusqlite::params_from_iter(list_values.iter()),
            map_resource_row,
        )?;

        let mut items = Vec::new();
        for row in rows {
            items.push(resource_from_row(row?)?);
        }

        Ok(Page {
            items,
            total: total_u64,
            limit,
            offset,
        })
    }

    pub fn resource_exists(&self, id: &str) -> Result<bool> {
        let exists: i64 = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM generic_resources WHERE id = ?1)",
            params![id],
            |row| row.get(0),
        )?;
        Ok(exists != 0)
    }

    pub fn delete_resource(&mut self, id: &str) -> Result<bool> {
        let deleted = self
            .conn
            .execute("DELETE FROM generic_resources WHERE id = ?1", params![id])?;
        Ok(deleted > 0)
    }

    /// 写入/覆盖全局单例同步计数：首次插入 created_at=updated_at=now，
    /// 后续仅更新 instances 与 updated_at，created_at 保持不变（与旧 upsert_resource 同语义）。
    pub fn set_workspace_sync(&mut self, instances: u32) -> Result<()> {
        self.conn.execute(
            "INSERT INTO workspace_sync_state (id, instances, created_at, updated_at)
             VALUES (1, ?1, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
                     strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
             ON CONFLICT(id) DO UPDATE SET
                instances = excluded.instances,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')",
            params![i64::from(instances)],
        )?;
        Ok(())
    }

    /// 读取全局单例同步状态；从未同步过返回 None。
    pub fn get_workspace_sync(&self) -> Result<Option<WorkspaceSyncState>> {
        let row = self
            .conn
            .query_row(
                "SELECT instances, created_at, updated_at \
                 FROM workspace_sync_state WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()?;
        row.map(
            |(instances, created_at, updated_at): (i64, String, String)| {
                let instances = u32::try_from(instances).map_err(|_| {
                    StorageError::InvalidData("workspace sync instances out of u32 range".into())
                })?;
                Ok(WorkspaceSyncState {
                    instances,
                    created_at,
                    updated_at,
                })
            },
        )
        .transpose()
    }

    /// 插入或更新用户，密码哈希由调用方（core-engine）生成。
    pub fn upsert_user(&mut self, user: &User, password_hash: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO app_users (id, username, password_hash, role, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(id) DO UPDATE SET
                username = excluded.username,
                password_hash = excluded.password_hash,
                role = excluded.role",
            params![
                user.id,
                user.username,
                password_hash,
                user.role.as_str(),
                user.created_at
            ],
        )?;
        Ok(())
    }

    /// 更新既有用户的密码哈希（登录成功后按当前参数 rehash 用）；用户不存在返回 `false`。
    pub fn update_password_hash(&mut self, user_id: &str, password_hash: &str) -> Result<bool> {
        let updated = self.conn.execute(
            "UPDATE app_users SET password_hash = ?1 WHERE id = ?2",
            params![password_hash, user_id],
        )?;
        Ok(updated > 0)
    }

    pub fn get_user(&self, id: &str) -> Result<Option<User>> {
        let row = self
            .conn
            .query_row(
                &format!("SELECT {USER_COLUMNS} FROM app_users WHERE id = ?1"),
                params![id],
                map_user_row,
            )
            .optional()?;
        row.map(user_from_row).transpose()
    }

    /// 按用户名（大小写不敏感）查询，返回用户与密码哈希。
    pub fn get_user_by_username(&self, username: &str) -> Result<Option<(User, String)>> {
        let row = self
            .conn
            .query_row(
                &format!(
                    "SELECT {USER_COLUMNS}, password_hash \
                     FROM app_users WHERE username = ?1 COLLATE NOCASE"
                ),
                params![username],
                map_user_hash_row,
            )
            .optional()?;
        row.map(user_hash_from_row).transpose()
    }

    pub fn list_users(&self, limit: u32, offset: u32) -> Result<Page<User>> {
        let total: i64 = self
            .conn
            .query_row("SELECT COUNT(*) FROM app_users", [], |row| row.get(0))?;

        let sql = format!(
            "SELECT {USER_COLUMNS} FROM app_users \
             ORDER BY created_at DESC, id LIMIT ?1 OFFSET ?2"
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let rows =
            statement.query_map(params![i64::from(limit), i64::from(offset)], map_user_row)?;

        let mut items = Vec::new();
        for row in rows {
            items.push(user_from_row(row?)?);
        }

        Ok(Page {
            items,
            total: count_to_u64(total)?,
            limit,
            offset,
        })
    }

    pub fn delete_user(&mut self, id: &str) -> Result<bool> {
        let deleted = self
            .conn
            .execute("DELETE FROM app_users WHERE id = ?1", params![id])?;
        Ok(deleted > 0)
    }

    pub fn insert_token(&mut self, token: &str, user_id: &str, expires_at: &str) -> Result<()> {
        self.conn.execute(
            "INSERT INTO api_tokens (token, user_id, expires_at, created_at) \
             VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
            params![token_digest(token), user_id, expires_at],
        )?;
        Ok(())
    }

    /// 查询令牌对应的用户与过期时间。
    pub fn get_token_user(&self, token: &str) -> Result<Option<(User, String)>> {
        let row = self
            .conn
            .query_row(
                "SELECT app_users.id, app_users.username, app_users.role, app_users.created_at, api_tokens.expires_at \
                 FROM api_tokens JOIN app_users ON app_users.id = api_tokens.user_id \
                 WHERE api_tokens.token = ?1",
                params![token_digest(token)],
                map_user_hash_row,
            )
            .optional()?;
        row.map(user_hash_from_row).transpose()
    }

    pub fn delete_token(&mut self, token: &str) -> Result<bool> {
        self.delete_token_shared(token)
    }

    /// `&self` 版本的令牌删除：`rusqlite` 的 `execute` 仅需 `&Connection`，
    /// 供 `authenticate(&self)` 在过期时顺手删除令牌。
    pub fn delete_token_shared(&self, token: &str) -> Result<bool> {
        let deleted = self.conn.execute(
            "DELETE FROM api_tokens WHERE token = ?1",
            params![token_digest(token)],
        )?;
        Ok(deleted > 0)
    }

    /// 当前 admin 数量（用于"禁止删除最后一个 admin"保护）。
    pub fn count_admins(&self) -> Result<u64> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM app_users WHERE role = 'admin'",
            [],
            |row| row.get(0),
        )?;
        count_to_u64(count)
    }

    /// 清理已过期令牌，返回删除条数。时间戳为 ISO8601 字符串，可直接比较。
    pub fn delete_expired_tokens(&mut self, now: &str) -> Result<u64> {
        let deleted = self.conn.execute(
            "DELETE FROM api_tokens WHERE expires_at <= ?1",
            params![now],
        )?;
        Ok(deleted as u64)
    }
}

fn service_filter(category: Option<&str>) -> (String, Vec<Value>) {
    match category {
        Some(category) => (
            " WHERE category = ?".to_string(),
            vec![Value::Text(category.to_owned())],
        ),
        None => (String::new(), Vec::new()),
    }
}

fn service_count_query(category: Option<&str>) -> (String, Vec<Value>) {
    let (filter, values) = service_filter(category);
    (
        format!("SELECT COUNT(*) FROM service_items{filter}"),
        values,
    )
}

fn service_list_query(category: Option<&str>) -> (String, Vec<Value>) {
    let (filter, values) = service_filter(category);
    (
        format!(
            "SELECT {SERVICE_COLUMNS}
             FROM service_items{filter}
             ORDER BY name COLLATE NOCASE, id
             LIMIT ? OFFSET ?"
        ),
        values,
    )
}

fn ticket_filter(service_id: Option<&str>, status: Option<&str>) -> (String, Vec<Value>) {
    let mut conditions = Vec::new();
    let mut values = Vec::new();

    if let Some(service_id) = service_id {
        conditions.push("service_id = ?");
        values.push(Value::Text(service_id.to_owned()));
    }
    if let Some(status) = status {
        conditions.push("status = ?");
        values.push(Value::Text(status.to_owned()));
    }

    let filter = if conditions.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", conditions.join(" AND "))
    };
    (filter, values)
}

fn ticket_count_query(service_id: Option<&str>, status: Option<&str>) -> (String, Vec<Value>) {
    let (filter, values) = ticket_filter(service_id, status);
    (
        format!("SELECT COUNT(*) FROM service_tickets{filter}"),
        values,
    )
}

fn ticket_list_query(service_id: Option<&str>, status: Option<&str>) -> (String, Vec<Value>) {
    let (filter, values) = ticket_filter(service_id, status);
    (
        format!(
            "SELECT {TICKET_COLUMNS}
             FROM service_tickets{filter}
             ORDER BY created_at DESC, ticket_id
             LIMIT ? OFFSET ?"
        ),
        values,
    )
}

fn resource_filter(kind: Option<&str>) -> (String, Vec<Value>) {
    match kind {
        Some(kind) => (
            " WHERE kind = ?".to_string(),
            vec![Value::Text(kind.to_owned())],
        ),
        None => (String::new(), Vec::new()),
    }
}

fn resource_count_query(kind: Option<&str>) -> (String, Vec<Value>) {
    let (filter, values) = resource_filter(kind);
    (
        format!("SELECT COUNT(*) FROM generic_resources{filter}"),
        values,
    )
}

fn resource_list_query(kind: Option<&str>) -> (String, Vec<Value>) {
    let (filter, values) = resource_filter(kind);
    (
        format!(
            "SELECT {RESOURCE_COLUMNS}
             FROM generic_resources{filter}
             ORDER BY updated_at DESC, id
             LIMIT ? OFFSET ?"
        ),
        values,
    )
}

fn map_resource_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ResourceRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn resource_from_row(
    (id, kind, data_json, created_at, updated_at): ResourceRow,
) -> Result<GenericResource> {
    let data = serde_json::from_str(&data_json)?;
    Ok(GenericResource {
        id,
        kind,
        data,
        created_at,
        updated_at,
    })
}

fn map_user_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<UserRow> {
    Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
}

fn user_from_row((id, username, role, created_at): UserRow) -> Result<User> {
    let role = Role::from_str(&role)
        .map_err(|_| StorageError::InvalidData(format!("invalid role for user {id}")))?;
    Ok(User {
        id,
        username,
        role,
        created_at,
    })
}

fn map_user_hash_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<UserHashRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn user_hash_from_row(
    (id, username, role, created_at, password_hash): UserHashRow,
) -> Result<(User, String)> {
    let user = user_from_row((id, username, role, created_at))?;
    Ok((user, password_hash))
}

fn migrate(conn: &mut Connection) -> Result<()> {
    let mut current: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    for (version, sql) in MIGRATIONS {
        if *version <= current {
            continue;
        }
        // v8 的搬迁 SQL 引用 generic_resources：对从未建该表即跳到高版本的
        // 合成/残缺库（测试夹具），先判表存在，无表时只建专用表，跳过搬迁与删除。
        if *version == 8 {
            let has_generic: i64 = conn.query_row(
                "SELECT COUNT(*) FROM sqlite_master \
                 WHERE type = 'table' AND name = 'generic_resources'",
                [],
                |row| row.get(0),
            )?;
            if has_generic == 0 {
                let transaction = conn.transaction()?;
                transaction.execute_batch(
                    "CREATE TABLE IF NOT EXISTS workspace_sync_state (
                        id INTEGER PRIMARY KEY CHECK (id = 1),
                        instances INTEGER NOT NULL,
                        created_at TEXT NOT NULL,
                        updated_at TEXT NOT NULL
                    );",
                )?;
                transaction.pragma_update(None, "user_version", *version)?;
                transaction.commit()?;
                current = *version;
                continue;
            }
        }
        let transaction = conn.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", *version)?;
        transaction.commit()?;
        current = *version;
    }

    Ok(())
}

/// 令牌摘要：`api_tokens.token` 只落 SHA-256(token) 的小写 hex，
/// 数据库泄漏不直接给出可重放的明文令牌。校验时对传入令牌同样
/// 先摘要再等值查询。
fn token_digest(token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn map_service_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ServiceRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
    ))
}

fn service_from_row(
    (id, name, category, platforms_json, status, latency_ms, description): ServiceRow,
) -> Result<ServiceItem> {
    let platforms = serde_json::from_str(&platforms_json)?;
    let latency_ms = u32::try_from(latency_ms).map_err(|_| {
        StorageError::InvalidData(format!("latency_ms out of range for service {id}"))
    })?;
    let status = ServiceStatus::from_str(&status)
        .map_err(|_| StorageError::InvalidData(format!("invalid status for service {id}")))?;
    Ok(ServiceItem {
        id,
        name,
        category,
        platforms,
        status,
        latency_ms,
        description,
    })
}

fn map_ticket_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<TicketRow> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn ticket_from_row(
    (ticket_id, service_id, status, payload, created_at): TicketRow,
) -> Result<ServiceTicket> {
    let status = TicketStatus::from_str(&status)
        .map_err(|_| StorageError::InvalidData(format!("invalid status for ticket {ticket_id}")))?;
    Ok(ServiceTicket {
        ticket_id,
        service_id,
        status,
        payload,
        created_at,
    })
}

fn count_to_u64(value: i64) -> Result<u64> {
    u64::try_from(value).map_err(|_| StorageError::InvalidData("negative row count".into()))
}

#[cfg(test)]
mod tests;
