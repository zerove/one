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

        let (list_sql, mut list_values) = service_list_query(category);
        list_values.push(Value::Integer(i64::from(limit)));
        list_values.push(Value::Integer(i64::from(offset)));

        let mut statement = self.conn.prepare(&list_sql)?;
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
            total: count_to_u64(total)?,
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

        let (list_sql, mut list_values) = ticket_list_query(service_id, status);
        list_values.push(Value::Integer(i64::from(limit)));
        list_values.push(Value::Integer(i64::from(offset)));

        let mut statement = self.conn.prepare(&list_sql)?;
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
            total: count_to_u64(total)?,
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

        let (list_sql, mut list_values) = resource_list_query(kind);
        list_values.push(Value::Integer(i64::from(limit)));
        list_values.push(Value::Integer(i64::from(offset)));

        let mut statement = self.conn.prepare(&list_sql)?;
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
            total: count_to_u64(total)?,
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
        let mut statement = self.conn.prepare(&sql)?;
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
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn sample(id: &str, name: &str, category: &str) -> ServiceItem {
        ServiceItem {
            id: id.into(),
            name: name.into(),
            category: category.into(),
            platforms: vec!["web".into(), "desktop".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 12,
            description: "sample service".into(),
        }
    }

    fn sample_ticket(id: &str, service: &str) -> ServiceTicket {
        ServiceTicket {
            ticket_id: id.into(),
            service_id: service.into(),
            status: TicketStatus::Open,
            payload: "please investigate".into(),
            created_at: String::new(),
        }
    }

    #[test]
    fn upserts_and_lists_services() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_service(&sample("svc-1", "Auth", "Security"))
            .unwrap();

        let page = database.get_services(None, 50, 0).unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].name, "Auth");

        let filtered = database.get_services(Some("Security"), 50, 0).unwrap();
        assert_eq!(filtered.total, 1);

        let missing = database.get_services(Some("Finance"), 50, 0).unwrap();
        assert_eq!(missing.total, 0);
        assert!(missing.items.is_empty());
    }

    #[test]
    fn upsert_updates_existing_row() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_service(&sample("svc-1", "Auth", "Security"))
            .unwrap();

        let mut updated = sample("svc-1", "Auth v2", "Security");
        updated.status = ServiceStatus::Degraded;
        updated.latency_ms = 250;
        database.upsert_service(&updated).unwrap();

        let page = database.get_services(None, 50, 0).unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].name, "Auth v2");
        assert_eq!(page.items[0].status, ServiceStatus::Degraded);
        assert_eq!(page.items[0].latency_ms, 250);
    }

    #[test]
    fn upserts_and_lists_generic_resources() {
        use shared_types::UpsertResourceRequest;

        let mut database = Database::new(":memory:").unwrap();
        let created = database
            .upsert_resource(&UpsertResourceRequest {
                id: "res-1".into(),
                kind: "article".into(),
                data: serde_json::json!({ "title": "Hello" }),
            })
            .unwrap();
        assert_eq!(created.kind, "article");
        assert_eq!(created.data["title"], "Hello");

        let updated = database
            .upsert_resource(&UpsertResourceRequest {
                id: "res-1".into(),
                kind: "article".into(),
                data: serde_json::json!({ "title": "Hello v2" }),
            })
            .unwrap();
        assert_eq!(updated.data["title"], "Hello v2");
        assert_eq!(updated.created_at, created.created_at);

        database
            .upsert_resource(&UpsertResourceRequest {
                id: "res-2".into(),
                kind: "user".into(),
                data: serde_json::json!({ "name": "Ada" }),
            })
            .unwrap();

        let all = database.list_resources(None, 50, 0).unwrap();
        assert_eq!(all.total, 2);

        let articles = database.list_resources(Some("article"), 50, 0).unwrap();
        assert_eq!(articles.total, 1);
        assert_eq!(articles.items[0].id, "res-1");

        assert!(database.delete_resource("res-1").unwrap());
        assert!(!database.delete_resource("res-1").unwrap());
        assert!(database.get_resource("res-1").unwrap().is_none());
    }

    #[test]
    fn lists_services_in_stable_name_order() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_service(&sample("svc-2", "Zeta", "A"))
            .unwrap();
        database
            .upsert_service(&sample("svc-1", "Alpha", "B"))
            .unwrap();

        let names: Vec<String> = database
            .get_services(None, 50, 0)
            .unwrap()
            .items
            .into_iter()
            .map(|item| item.name)
            .collect();
        assert_eq!(names, ["Alpha", "Zeta"]);
    }

    #[test]
    fn paginates_services() {
        let mut database = Database::new(":memory:").unwrap();
        for index in 0..3 {
            database
                .upsert_service(&sample(
                    &format!("svc-{index}"),
                    &format!("Service {index}"),
                    "Ops",
                ))
                .unwrap();
        }

        let first = database.get_services(None, 2, 0).unwrap();
        assert_eq!(first.total, 3);
        assert_eq!(first.items.len(), 2);
        assert_eq!(first.limit, 2);

        let second = database.get_services(None, 2, 2).unwrap();
        assert_eq!(second.total, 3);
        assert_eq!(second.items.len(), 1);
        assert_eq!(second.offset, 2);
    }

    #[test]
    fn ticket_crud_and_filters() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_service(&sample("svc-1", "Auth", "Security"))
            .unwrap();
        database
            .insert_ticket(&sample_ticket("ticket-1", "svc-1"))
            .unwrap();

        let ticket = database.get_ticket("ticket-1").unwrap().unwrap();
        assert_eq!(ticket.status, TicketStatus::Open);
        assert!(!ticket.created_at.is_empty());

        let page = database.list_tickets(Some("svc-1"), None, 50, 0).unwrap();
        assert_eq!(page.total, 1);

        let other_service = database.list_tickets(Some("svc-2"), None, 50, 0).unwrap();
        assert_eq!(other_service.total, 0);

        assert!(database
            .update_ticket_status("ticket-1", TicketStatus::InProgress)
            .unwrap());

        let in_progress = database
            .list_tickets(None, Some(TicketStatus::InProgress), 50, 0)
            .unwrap();
        assert_eq!(in_progress.total, 1);
        assert_eq!(in_progress.items[0].status, TicketStatus::InProgress);

        assert!(!database
            .update_ticket_status("missing", TicketStatus::Closed)
            .unwrap());
    }

    #[test]
    fn missing_ticket_returns_none() {
        let database = Database::new(":memory:").unwrap();
        assert!(database.get_ticket("missing").unwrap().is_none());
    }

    #[test]
    fn ticket_requires_an_existing_service() {
        let mut database = Database::new(":memory:").unwrap();
        let error = database
            .insert_ticket(&sample_ticket("ticket-1", "missing"))
            .unwrap_err();
        assert!(matches!(error, StorageError::Database(_)));
    }

    #[test]
    fn fresh_database_is_at_latest_migration() {
        let database = Database::new(":memory:").unwrap();
        let version: i64 = database
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 8);

        let tickets: i64 = database
            .conn
            .query_row("SELECT COUNT(*) FROM service_tickets", [], |row| row.get(0))
            .unwrap();
        assert_eq!(tickets, 0);
    }

    #[test]
    fn migrates_legacy_database_without_tickets_table() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("legacy.db");

        {
            let connection = Connection::open(&path).unwrap();
            connection
                .execute_batch(
                    "
                    CREATE TABLE service_items (
                        id TEXT PRIMARY KEY,
                        name TEXT NOT NULL,
                        category TEXT NOT NULL,
                        platforms TEXT NOT NULL,
                        status TEXT NOT NULL,
                        latency_ms INTEGER NOT NULL,
                        description TEXT NOT NULL
                    );
                    PRAGMA user_version = 1;
                    ",
                )
                .unwrap();
        }

        let database = Database::new(&path).unwrap();
        let version: i64 = database
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 8);

        let tickets: i64 = database
            .conn
            .query_row("SELECT COUNT(*) FROM service_tickets", [], |row| row.get(0))
            .unwrap();
        assert_eq!(tickets, 0);
    }

    #[test]
    fn migrates_v2_database_by_dropping_tenant_id() {
        let directory = tempdir().unwrap();
        let path = directory.path().join("v2.db");

        {
            let connection = Connection::open(&path).unwrap();
            connection
                .execute_batch(
                    "
                    CREATE TABLE service_items (
                        id TEXT PRIMARY KEY,
                        name TEXT NOT NULL,
                        category TEXT NOT NULL,
                        platforms TEXT NOT NULL,
                        status TEXT NOT NULL,
                        latency_ms INTEGER NOT NULL,
                        description TEXT NOT NULL
                    );

                    CREATE TABLE service_tickets (
                        ticket_id TEXT PRIMARY KEY,
                        tenant_id TEXT NOT NULL,
                        service_id TEXT NOT NULL,
                        status TEXT NOT NULL,
                        payload TEXT NOT NULL,
                        created_at TEXT NOT NULL,
                        FOREIGN KEY (service_id) REFERENCES service_items (id)
                            ON UPDATE CASCADE ON DELETE RESTRICT
                    );

                    CREATE INDEX idx_service_tickets_tenant
                        ON service_tickets (tenant_id, created_at DESC);

                    INSERT INTO service_items
                        (id, name, category, platforms, status, latency_ms, description)
                    VALUES
                        ('svc-1', 'Auth', 'Security', '[\"web\"]', 'healthy', 12, 'legacy');

                    INSERT INTO service_tickets
                        (ticket_id, tenant_id, service_id, status, payload, created_at)
                    VALUES
                        ('ticket-legacy', 'tenant-a', 'svc-1', 'open', 'legacy payload',
                         '2026-01-01T00:00:00.000Z');

                    PRAGMA user_version = 2;
                    ",
                )
                .unwrap();
        }

        let database = Database::new(&path).unwrap();
        let version: i64 = database
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 8);

        let columns: Vec<String> = database
            .conn
            .prepare("PRAGMA table_info(service_tickets)")
            .unwrap()
            .query_map([], |row| row.get(1))
            .unwrap()
            .collect::<rusqlite::Result<Vec<String>>>()
            .unwrap();
        assert!(!columns.iter().any(|column| column == "tenant_id"));

        let ticket = database.get_ticket("ticket-legacy").unwrap().unwrap();
        assert_eq!(ticket.service_id, "svc-1");
        assert_eq!(ticket.payload, "legacy payload");

        let indexes: Vec<String> = database
            .conn
            .prepare("PRAGMA index_list(service_tickets)")
            .unwrap()
            .query_map([], |row| row.get(1))
            .unwrap()
            .collect::<rusqlite::Result<Vec<String>>>()
            .unwrap();
        assert!(!indexes
            .iter()
            .any(|index| index == "idx_service_tickets_tenant"));
    }

    #[test]
    fn invalid_service_status_is_reported_as_data_error() {
        let database = Database::new(":memory:").unwrap();
        database
            .conn
            .execute(
                "INSERT INTO service_items
                    (id, name, category, platforms, status, latency_ms, description)
                 VALUES ('svc-1', 'Auth', 'Security', '[\"web\"]', 'broken', 12, 'x')",
                [],
            )
            .unwrap();

        let error = database.get_service("svc-1").unwrap_err();
        assert!(matches!(error, StorageError::InvalidData(_)));
    }

    #[test]
    fn list_queries_use_indexes_without_temporary_sorts() {
        let database = Database::new(":memory:").unwrap();
        let cases = [
            (
                "services without filter",
                service_list_query(None),
                "idx_service_items_name",
            ),
            (
                "services by category",
                service_list_query(Some("Security")),
                "idx_service_items_category_name",
            ),
            (
                "tickets without filter",
                ticket_list_query(None, None),
                "idx_service_tickets_created",
            ),
            (
                "tickets by service",
                ticket_list_query(Some("svc-1"), None),
                "idx_service_tickets_service_created",
            ),
            (
                "tickets by status",
                ticket_list_query(None, Some("open")),
                "idx_service_tickets_status_created",
            ),
            (
                "tickets by service and status",
                ticket_list_query(Some("svc-1"), Some("open")),
                "idx_service_tickets_service_status_created",
            ),
        ];

        for (label, (sql, mut values), expected_index) in cases {
            values.push(Value::Integer(50));
            values.push(Value::Integer(0));
            let plan = explain_plan(&database.conn, &sql, &values).join(" | ");
            assert!(
                plan.contains(expected_index),
                "{label}: expected {expected_index}, plan: {plan}"
            );
            assert!(
                !plan.contains("TEMP B-TREE"),
                "{label}: query still sorts at runtime: {plan}"
            );
        }
    }

    // ---- 迁移 6：用户与令牌 ----

    fn sample_user(id: &str, username: &str) -> User {
        User {
            id: id.into(),
            username: username.into(),
            role: Role::Viewer,
            created_at: "2026-01-01T00:00:00.000Z".into(),
        }
    }

    #[test]
    fn migration_5_to_6_upgrades_existing_database() {
        let conn = Connection::open_in_memory().unwrap();
        // 构造一个停在 version 5 的旧库（不含 app_users / api_tokens）。
        conn.execute_batch(
            "CREATE TABLE service_items (
                 id TEXT PRIMARY KEY, name TEXT NOT NULL, category TEXT NOT NULL,
                 platforms TEXT NOT NULL, status TEXT NOT NULL, latency_ms INTEGER NOT NULL,
                 description TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL
             );
             PRAGMA user_version = 5;",
        )
        .unwrap();
        // 旧库没有 app_users。
        let has_users_before: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='app_users'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(has_users_before, 0);

        let mut conn = conn;
        migrate(&mut conn).unwrap();

        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 8);
        let has_users_after: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name='app_users'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(has_users_after, 1);
    }

    #[test]
    fn username_uniqueness_is_case_insensitive() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "Alice"), "hash")
            .unwrap();
        // 不同 id，但用户名仅大小写不同 -> UNIQUE 冲突
        let err = database
            .upsert_user(&sample_user("u2", "alice"), "hash")
            .unwrap_err();
        assert!(matches!(err, StorageError::Database(_)));

        // 大小写不敏感查询能找到
        assert!(database.get_user_by_username("aLICE").unwrap().is_some());
    }

    #[test]
    fn token_expiry_cleanup_and_user_token_query() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();

        database
            .insert_token("t-live", "u1", "2999-01-01T00:00:00.000Z")
            .unwrap();
        database
            .insert_token("t-dead", "u1", "2000-01-01T00:00:00.000Z")
            .unwrap();

        // get_token_user 返回 user + expires_at，不过滤过期
        let (user, expires_at) = database.get_token_user("t-dead").unwrap().unwrap();
        assert_eq!(user.username, "alice");
        assert_eq!(expires_at, "2000-01-01T00:00:00.000Z");

        // 字符串比较判过期 + 清理
        let removed = database
            .delete_expired_tokens("2026-01-01T00:00:00.000Z")
            .unwrap();
        assert_eq!(removed, 1);
        assert!(database.get_token_user("t-dead").unwrap().is_none());
        assert!(database.get_token_user("t-live").unwrap().is_some());
    }

    #[test]
    fn token_stored_as_digest_not_plaintext() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        database
            .insert_token("secret-token", "u1", "2999-01-01T00:00:00.000Z")
            .unwrap();

        // 落盘的是 SHA-256 摘要而非明文：明文不可直接查到，摘要可查到。
        let plaintext_rows: i64 = database
            .conn
            .query_row(
                "SELECT COUNT(*) FROM api_tokens WHERE token = 'secret-token'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(plaintext_rows, 0);
        let digest_rows: i64 = database
            .conn
            .query_row(
                "SELECT COUNT(*) FROM api_tokens WHERE token = ?1",
                [token_digest("secret-token")],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(digest_rows, 1);
        // 明文往返仍成立：按明文查询/登出走摘要比对。
        assert!(database.get_token_user("secret-token").unwrap().is_some());
        assert!(database.delete_token("secret-token").unwrap());
        assert!(database.get_token_user("secret-token").unwrap().is_none());
    }

    #[test]
    fn migration_6_to_7_drops_existing_tokens() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE app_users (
                 id TEXT PRIMARY KEY, username TEXT NOT NULL UNIQUE COLLATE NOCASE,
                 password_hash TEXT NOT NULL, role TEXT NOT NULL, created_at TEXT NOT NULL
             );
             CREATE TABLE api_tokens (
                 token TEXT PRIMARY KEY, user_id TEXT NOT NULL,
                 expires_at TEXT NOT NULL, created_at TEXT NOT NULL,
                 FOREIGN KEY (user_id) REFERENCES app_users (id) ON UPDATE CASCADE ON DELETE CASCADE
             );
             PRAGMA user_version = 6;",
        )
        .unwrap();
        conn.execute(
            "INSERT INTO app_users (id, username, password_hash, role, created_at) \
             VALUES ('u1', 'alice', 'hash', 'viewer', '2026-01-01T00:00:00.000Z')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO api_tokens (token, user_id, expires_at, created_at) \
             VALUES ('old-plaintext', 'u1', '2999-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            [],
        )
        .unwrap();
        migrate(&mut conn).unwrap();
        let version: i64 = conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();
        assert_eq!(version, 8);
        // 存量明文令牌不搬迁（摘要无法反解）：表清空，用户须重新登录。
        let rows: i64 = conn
            .query_row("SELECT COUNT(*) FROM api_tokens", [], |row| row.get(0))
            .unwrap();
        assert_eq!(rows, 0);
    }

    #[test]
    fn deleting_user_cascades_to_tokens() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        database
            .insert_token("t1", "u1", "2999-01-01T00:00:00.000Z")
            .unwrap();
        assert!(database.get_token_user("t1").unwrap().is_some());

        assert!(database.delete_user("u1").unwrap());
        // 级联删除令牌
        assert!(database.get_token_user("t1").unwrap().is_none());
    }

    #[test]
    fn list_users_paginates_and_counts_admins() {
        let mut database = Database::new(":memory:").unwrap();
        let mut admin = sample_user("a1", "root");
        admin.role = Role::Admin;
        database.upsert_user(&admin, "hash").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        database
            .upsert_user(&sample_user("u2", "bob"), "hash")
            .unwrap();

        let page = database.list_users(2, 0).unwrap();
        assert_eq!(page.total, 3);
        assert_eq!(page.items.len(), 2);
        assert_eq!(database.count_admins().unwrap(), 1);
    }

    fn explain_plan(conn: &Connection, sql: &str, values: &[Value]) -> Vec<String> {
        let mut statement = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
        statement
            .query_map(rusqlite::params_from_iter(values.iter()), |row| row.get(3))
            .unwrap()
            .collect::<rusqlite::Result<Vec<String>>>()
            .unwrap()
    }

    #[test]
    fn delete_token_missing_and_second_delete_return_false() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        // 从未插入的 token：DELETE 影响 0 行 -> false。
        assert!(!database.delete_token("never-inserted").unwrap());
        assert!(!database.delete_token_shared("never-inserted").unwrap());

        database
            .insert_token("secret-token", "u1", "2999-01-01T00:00:00.000Z")
            .unwrap();
        assert!(database.delete_token("secret-token").unwrap());
        // 重复删除：第二次影响 0 行 -> false。
        assert!(!database.delete_token("secret-token").unwrap());
        assert!(!database.delete_token_shared("secret-token").unwrap());
    }

    #[test]
    fn delete_token_shared_wrong_token_returns_false_and_keeps_original() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        database
            .insert_token("secret-token", "u1", "2999-01-01T00:00:00.000Z")
            .unwrap();

        // digest 比对：错一字（末尾多一字符）或改一字，摘要均不同 -> false，原 token 不受影响。
        assert!(!database.delete_token_shared("secret-tokenX").unwrap());
        assert!(!database.delete_token_shared("secret-tokem").unwrap());
        assert!(database.get_token_user("secret-token").unwrap().is_some());

        // 正确的 &self 版本删除成功且第二次为 false。
        assert!(database.delete_token_shared("secret-token").unwrap());
        assert!(!database.delete_token_shared("secret-token").unwrap());
        assert!(database.get_token_user("secret-token").unwrap().is_none());
    }

    #[test]
    fn delete_expired_tokens_at_exact_expiry_boundary() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        let now = "2026-01-01T00:00:00.000Z";
        database.insert_token("t-eq", "u1", now).unwrap();
        database
            .insert_token("t-live", "u1", "2999-01-01T00:00:00.000Z")
            .unwrap();

        // WHERE expires_at <= now：恰等于 now 也被删；若实现误用 < 则此处为 0。
        let removed = database.delete_expired_tokens(now).unwrap();
        assert_eq!(removed, 1);
        assert!(database.get_token_user("t-eq").unwrap().is_none());
        assert!(database.get_token_user("t-live").unwrap().is_some());
        // 再次以同一 now 清理：已无过期 token -> 0。
        assert_eq!(database.delete_expired_tokens(now).unwrap(), 0);
    }

    #[test]
    fn count_admins_zero_viewer_not_counted_and_decrement_on_delete() {
        let mut database = Database::new(":memory:").unwrap();
        // 空库：0 admin。
        assert_eq!(database.count_admins().unwrap(), 0);

        // 仅 viewer（sample_user 默认 Role::Viewer）：不计入。
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        assert_eq!(database.count_admins().unwrap(), 0);

        let mut admin1 = sample_user("a1", "root");
        admin1.role = Role::Admin;
        database.upsert_user(&admin1, "hash").unwrap();
        let mut admin2 = sample_user("a2", "root2");
        admin2.role = Role::Admin;
        database.upsert_user(&admin2, "hash").unwrap();
        assert_eq!(database.count_admins().unwrap(), 2);

        // 删一个 admin 后递减；删 viewer 不影响计数。
        assert!(database.delete_user("a1").unwrap());
        assert_eq!(database.count_admins().unwrap(), 1);
        assert!(database.delete_user("u1").unwrap());
        assert_eq!(database.count_admins().unwrap(), 1);
        assert!(database.delete_user("a2").unwrap());
        assert_eq!(database.count_admins().unwrap(), 0);
    }

    #[test]
    fn count_to_u64_negative_errors_and_non_negative_passthrough() {
        assert_eq!(count_to_u64(0).unwrap(), 0);
        assert_eq!(count_to_u64(42).unwrap(), 42);
        assert_eq!(count_to_u64(i64::MAX).unwrap(), i64::MAX as u64);

        for negative in [-1, i64::MIN] {
            let err = count_to_u64(negative).unwrap_err();
            assert!(
                matches!(&err, StorageError::InvalidData(msg) if msg == "negative row count"),
                "negative={negative} err={err:?}"
            );
        }
    }

    #[test]
    fn service_exists_follows_upsert_and_same_id_update() {
        let mut database = Database::new(":memory:").unwrap();
        // 空库：目标 id、异 id、空串均为 false。
        assert!(!database.service_exists("svc-1").unwrap());
        assert!(!database.service_exists("svc-other").unwrap());
        assert!(!database.service_exists("").unwrap());
        assert!(database.get_service("svc-1").unwrap().is_none());

        database
            .upsert_service(&sample("svc-1", "Auth", "Security"))
            .unwrap();
        assert!(database.service_exists("svc-1").unwrap());
        assert!(!database.service_exists("svc-other").unwrap());
        assert!(!database.service_exists("").unwrap());

        // 同 id upsert 更新后仍为 true，且不新增行（total 仍为 1），get 验到更新值。
        let mut updated = sample("svc-1", "Auth v2", "Security");
        updated.status = ServiceStatus::Degraded;
        updated.latency_ms = 250;
        database.upsert_service(&updated).unwrap();
        assert!(database.service_exists("svc-1").unwrap());
        assert!(!database.service_exists("svc-other").unwrap());
        let stored = database.get_service("svc-1").unwrap().unwrap();
        assert_eq!(stored.name, "Auth v2");
        assert_eq!(stored.status, ServiceStatus::Degraded);
        assert_eq!(stored.latency_ms, 250);
        assert_eq!(database.get_services(None, 50, 0).unwrap().total, 1);
        // 注：storage-db 无 delete_service API，删除后为 false 的分支在
        // resource_exists_follows_upsert_update_and_delete 中以 resource 侧覆盖。
    }

    #[test]
    fn resource_exists_follows_upsert_update_and_delete() {
        use shared_types::UpsertResourceRequest;

        let mut database = Database::new(":memory:").unwrap();
        // 空库：目标 id、异 id、空串均为 false。
        assert!(!database.resource_exists("res-1").unwrap());
        assert!(!database.resource_exists("res-other").unwrap());
        assert!(!database.resource_exists("").unwrap());
        assert!(database.get_resource("res-1").unwrap().is_none());

        database
            .upsert_resource(&UpsertResourceRequest {
                id: "res-1".into(),
                kind: "article".into(),
                data: serde_json::json!({ "title": "Hello" }),
            })
            .unwrap();
        assert!(database.resource_exists("res-1").unwrap());
        assert!(!database.resource_exists("res-other").unwrap());
        assert!(!database.resource_exists("").unwrap());

        // 同 id upsert 更新后仍为 true，且不新增行（total 仍为 1），get 验到更新值。
        database
            .upsert_resource(&UpsertResourceRequest {
                id: "res-1".into(),
                kind: "article".into(),
                data: serde_json::json!({ "title": "Hello v2" }),
            })
            .unwrap();
        assert!(database.resource_exists("res-1").unwrap());
        assert!(!database.resource_exists("res-other").unwrap());
        let stored = database.get_resource("res-1").unwrap().unwrap();
        assert_eq!(stored.data["title"], "Hello v2");
        assert_eq!(database.list_resources(None, 50, 0).unwrap().total, 1);

        // 删除后为 false；重复删除仍为 false，异 id 不受影响（仍为 false）。
        assert!(database.delete_resource("res-1").unwrap());
        assert!(!database.resource_exists("res-1").unwrap());
        assert!(!database.resource_exists("res-other").unwrap());
        assert!(database.get_resource("res-1").unwrap().is_none());
        assert!(!database.delete_resource("res-1").unwrap());
        assert!(!database.resource_exists("res-1").unwrap());
    }

    #[test]
    fn get_user_missing_and_upsert_updates_role_and_hash() {
        let mut database = Database::new(":memory:").unwrap();
        // 缺失分支：get_user / get_user_by_username 均为 None，delete 返回 false。
        assert!(database.get_user("u1").unwrap().is_none());
        assert!(database.get_user_by_username("alice").unwrap().is_none());
        assert!(!database.delete_user("u1").unwrap());

        database
            .upsert_user(&sample_user("u1", "alice"), "hash-v1")
            .unwrap();
        let stored = database.get_user("u1").unwrap().unwrap();
        assert_eq!(stored.username, "alice");
        assert_eq!(stored.role, Role::Viewer);
        assert_eq!(stored.created_at, "2026-01-01T00:00:00.000Z");
        let (_, hash) = database.get_user_by_username("alice").unwrap().unwrap();
        assert_eq!(hash, "hash-v1");

        // 同 id upsert：username/role/password_hash 更新，created_at 保留原值且不新增行。
        let mut updated = sample_user("u1", "alice-renamed");
        updated.role = Role::Operator;
        updated.created_at = "2999-01-01T00:00:00.000Z".into();
        database.upsert_user(&updated, "hash-v2").unwrap();
        let stored = database.get_user("u1").unwrap().unwrap();
        assert_eq!(stored.username, "alice-renamed");
        assert_eq!(stored.role, Role::Operator);
        assert_eq!(stored.created_at, "2026-01-01T00:00:00.000Z");
        assert!(database.get_user_by_username("alice").unwrap().is_none());
        let (_, hash) = database
            .get_user_by_username("ALICE-RENAMED")
            .unwrap()
            .unwrap();
        assert_eq!(hash, "hash-v2");
        assert_eq!(database.list_users(50, 0).unwrap().total, 1);
        assert!(database.delete_user("u1").unwrap());
        assert!(!database.delete_user("u1").unwrap());
        assert!(database.get_user("u1").unwrap().is_none());
    }

    #[test]
    fn insert_token_duplicate_and_unknown_user_are_database_errors() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_user(&sample_user("u1", "alice"), "hash")
            .unwrap();
        database
            .insert_token("tok", "u1", "2999-01-01T00:00:00.000Z")
            .unwrap();

        // 同一明文 token 二次插入命中 digest 主键冲突，原 token 的 expires_at 不被覆盖。
        let err = database
            .insert_token("tok", "u1", "2000-01-01T00:00:00.000Z")
            .unwrap_err();
        assert!(matches!(err, StorageError::Database(_)), "err={err:?}");
        let (_, expires_at) = database.get_token_user("tok").unwrap().unwrap();
        assert_eq!(expires_at, "2999-01-01T00:00:00.000Z");

        // 外键指向不存在的用户 -> Database 错误，且不落行。
        let err = database
            .insert_token("tok-orphan", "missing-user", "2999-01-01T00:00:00.000Z")
            .unwrap_err();
        assert!(matches!(err, StorageError::Database(_)), "err={err:?}");
        assert!(database.get_token_user("tok-orphan").unwrap().is_none());
        assert!(database.get_token_user("").unwrap().is_none());
        // 未插入 token 的过期清理不受失败插入影响：2999 年前无过期行。
        assert_eq!(
            database
                .delete_expired_tokens("2998-01-01T00:00:00.000Z")
                .unwrap(),
            0
        );
    }

    #[test]
    fn invalid_user_role_and_ticket_status_are_invalid_data() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .conn
            .execute(
                "INSERT INTO app_users (id, username, password_hash, role, created_at) \
                 VALUES ('u-bad', 'bad', 'hash', 'root', '2026-01-01T00:00:00.000Z')",
                [],
            )
            .unwrap();
        let err = database.get_user("u-bad").unwrap_err();
        assert!(
            matches!(&err, StorageError::InvalidData(msg) if msg == "invalid role for user u-bad"),
            "err={err:?}"
        );
        let err = database.get_user_by_username("bad").unwrap_err();
        assert!(
            matches!(&err, StorageError::InvalidData(msg) if msg == "invalid role for user u-bad"),
            "err={err:?}"
        );

        database
            .upsert_service(&sample("svc-1", "Auth", "Security"))
            .unwrap();
        database
            .conn
            .execute(
                "INSERT INTO service_tickets (ticket_id, service_id, status, payload, created_at) \
                 VALUES ('t-bad', 'svc-1', 'broken', 'x', '2026-01-01T00:00:00.000Z')",
                [],
            )
            .unwrap();
        let err = database.get_ticket("t-bad").unwrap_err();
        assert!(
            matches!(&err, StorageError::InvalidData(msg) if msg == "invalid status for ticket t-bad"),
            "err={err:?}"
        );
    }

    #[test]
    fn pagination_boundaries_limit_zero_and_offset_beyond_end() {
        let mut database = Database::new(":memory:").unwrap();
        for index in 0..3 {
            database
                .upsert_service(&sample(
                    &format!("svc-{index}"),
                    &format!("Service {index}"),
                    "Ops",
                ))
                .unwrap();
            database
                .upsert_user(
                    &sample_user(&format!("u{index}"), &format!("user{index}")),
                    "hash",
                )
                .unwrap();
        }

        // limit=0：items 空但 total/echo 精确；offset 超末尾同样空页不报错。
        let zero = database.get_services(None, 0, 0).unwrap();
        assert_eq!(zero.total, 3);
        assert!(zero.items.is_empty());
        assert_eq!(zero.limit, 0);
        assert_eq!(zero.offset, 0);

        let beyond = database.get_services(None, 50, 3).unwrap();
        assert_eq!(beyond.total, 3);
        assert!(beyond.items.is_empty());
        assert_eq!(beyond.offset, 3);

        let users_zero = database.list_users(0, 0).unwrap();
        assert_eq!(users_zero.total, 3);
        assert!(users_zero.items.is_empty());
        let users_beyond = database.list_users(50, 99).unwrap();
        assert_eq!(users_beyond.total, 3);
        assert!(users_beyond.items.is_empty());
        assert_eq!(users_beyond.limit, 50);
        assert_eq!(users_beyond.offset, 99);
    }

    #[test]
    fn list_tickets_combined_filter_and_pagination_in_created_order() {
        let mut database = Database::new(":memory:").unwrap();
        database
            .upsert_service(&sample("svc-1", "Auth", "Security"))
            .unwrap();
        database
            .upsert_service(&sample("svc-2", "Billing", "Finance"))
            .unwrap();
        // 显式 created_at 使 ORDER BY created_at DESC, ticket_id 确定性可断言。
        for (ticket_id, service_id, status, created_at) in [
            ("t-1", "svc-1", "open", "2026-01-01T00:00:00.000Z"),
            ("t-2", "svc-1", "closed", "2026-01-03T00:00:00.000Z"),
            ("t-3", "svc-1", "open", "2026-01-02T00:00:00.000Z"),
            ("t-4", "svc-2", "open", "2026-01-04T00:00:00.000Z"),
        ] {
            database
                .conn
                .execute(
                    "INSERT INTO service_tickets \
                     (ticket_id, service_id, status, payload, created_at) \
                     VALUES (?1, ?2, ?3, 'p', ?4)",
                    params![ticket_id, service_id, status, created_at],
                )
                .unwrap();
        }

        // service_id + status 双过滤：仅 svc-1 的 open，按 created_at 倒序为 t-3, t-1。
        let combined = database
            .list_tickets(Some("svc-1"), Some(TicketStatus::Open), 50, 0)
            .unwrap();
        assert_eq!(combined.total, 2);
        let ids: Vec<&str> = combined
            .items
            .iter()
            .map(|ticket| ticket.ticket_id.as_str())
            .collect();
        assert_eq!(ids, ["t-3", "t-1"]);

        // 同一过滤下分页：limit=1, offset=1 取第二条，total 仍为过滤后总数。
        let second_page = database
            .list_tickets(Some("svc-1"), Some(TicketStatus::Open), 1, 1)
            .unwrap();
        assert_eq!(second_page.total, 2);
        assert_eq!(second_page.items.len(), 1);
        assert_eq!(second_page.items[0].ticket_id, "t-1");
        assert_eq!(second_page.limit, 1);
        assert_eq!(second_page.offset, 1);

        // 不匹配的组合过滤为精确空页。
        let empty = database
            .list_tickets(Some("svc-2"), Some(TicketStatus::Closed), 50, 0)
            .unwrap();
        assert_eq!(empty.total, 0);
        assert!(empty.items.is_empty());
    }

    // ---- Round-trip fidelity, conflicts, corrupt/missing DB (audit additions) ----

    fn open_memory() -> Result<Database> {
        Database::new(":memory:")
    }

    fn service_some(database: &Database, id: &str) -> Result<ServiceItem> {
        database
            .get_service(id)?
            .ok_or_else(|| StorageError::InvalidData(format!("expected service {id} to exist")))
    }

    fn resource_some(database: &Database, id: &str) -> Result<GenericResource> {
        database
            .get_resource(id)?
            .ok_or_else(|| StorageError::InvalidData(format!("expected resource {id} to exist")))
    }

    #[test]
    fn service_round_trip_unicode_empty_fields_and_large_values() -> Result<()> {
        let mut database = open_memory()?;
        let large_description: String = "服务描述 🚀 café — ".repeat(2048);
        let item = ServiceItem {
            id: "svc-ünicode-✓".into(),
            name: "认证服务 🔐".into(),
            category: String::new(),
            platforms: vec![String::new(), "wéb".into(), "桌面".into()],
            status: ServiceStatus::Down,
            latency_ms: u32::MAX,
            description: large_description.clone(),
        };
        database.upsert_service(&item)?;
        assert_eq!(service_some(&database, &item.id)?, item);
        assert!(database.service_exists(&item.id)?);
        // Empty category is a real filter value, distinct from None.
        assert_eq!(database.get_services(Some(""), 50, 0)?.total, 1);
        assert_eq!(database.get_services(Some(" "), 50, 0)?.total, 0);

        // Empty platforms vec and empty name/description round-trip exactly.
        let empty_fields = ServiceItem {
            id: "svc-empty".into(),
            name: String::new(),
            category: "Ops".into(),
            platforms: Vec::new(),
            status: ServiceStatus::Unknown,
            latency_ms: 0,
            description: String::new(),
        };
        database.upsert_service(&empty_fields)?;
        assert_eq!(service_some(&database, "svc-empty")?, empty_fields);
        assert_eq!(database.get_services(None, 50, 0)?.total, 2);
        Ok(())
    }

    #[test]
    fn resource_round_trip_unicode_empty_and_large_json_values() -> Result<()> {
        let mut database = open_memory()?;
        let large_text: String = "数据✓".repeat(4096);
        let data = serde_json::json!({
            "title": "标题 🔐",
            "empty": "",
            "nothing": null,
            "flag": true,
            "count": 9007199254740993_i64,
            "ratio": 1.5,
            "empty_array": [],
            "empty_object": {},
            "nested": {"tags": ["α", "", "β"]},
            "large": large_text,
        });
        let created = database.upsert_resource(&UpsertResourceRequest {
            id: "res-ü".into(),
            kind: String::new(),
            data: data.clone(),
        })?;
        assert_eq!(created.data, data);
        assert_eq!(created.kind, "");
        assert!(!created.created_at.is_empty());
        assert_eq!(resource_some(&database, "res-ü")?, created);
        // Empty kind filters exactly, distinct from None and from a space.
        assert_eq!(database.list_resources(Some(""), 50, 0)?.total, 1);
        assert_eq!(database.list_resources(Some(" "), 50, 0)?.total, 0);
        assert_eq!(database.list_resources(None, 50, 0)?.total, 1);

        // Update to empty/null payload: kind and data replaced, created_at kept.
        let updated = database.upsert_resource(&UpsertResourceRequest {
            id: "res-ü".into(),
            kind: "文档".into(),
            data: serde_json::Value::Null,
        })?;
        assert_eq!(updated.kind, "文档");
        assert_eq!(updated.data, serde_json::Value::Null);
        assert_eq!(updated.created_at, created.created_at);
        assert_eq!(database.list_resources(None, 50, 0)?.total, 1);
        Ok(())
    }

    #[test]
    fn ticket_round_trip_unicode_empty_and_duplicate_conflict() -> Result<()> {
        let mut database = open_memory()?;
        database.upsert_service(&sample("svc-1", "Auth", "Security"))?;

        let mut ticket = sample_ticket("t-ü", "svc-1");
        ticket.payload = "故障 🚨 café".repeat(512);
        ticket.status = TicketStatus::Resolved;
        database.insert_ticket(&ticket)?;
        let stored = database
            .get_ticket("t-ü")?
            .ok_or_else(|| StorageError::InvalidData("expected ticket t-ü".into()))?;
        assert_eq!(stored.payload, ticket.payload);
        assert_eq!(stored.status, TicketStatus::Resolved);
        assert_eq!(stored.service_id, "svc-1");
        assert!(!stored.created_at.is_empty());

        // Empty payload is storable and exact.
        let mut empty = sample_ticket("t-empty", "svc-1");
        empty.payload = String::new();
        database.insert_ticket(&empty)?;
        let stored_empty = database
            .get_ticket("t-empty")?
            .ok_or_else(|| StorageError::InvalidData("expected ticket t-empty".into()))?;
        assert_eq!(stored_empty.payload, "");

        // Duplicate ticket_id: Database error, original row untouched.
        let mut duplicate = sample_ticket("t-ü", "svc-1");
        duplicate.payload = "must not overwrite".into();
        duplicate.status = TicketStatus::Closed;
        let err = database.insert_ticket(&duplicate).unwrap_err();
        assert!(
            matches!(err, StorageError::Database(ref e) if e.to_string().contains("UNIQUE")),
            "err={err:?}"
        );
        let after = database
            .get_ticket("t-ü")?
            .ok_or_else(|| StorageError::InvalidData("expected ticket t-ü".into()))?;
        assert_eq!(after.payload, ticket.payload);
        assert_eq!(after.status, TicketStatus::Resolved);
        assert_eq!(database.list_tickets(None, None, 50, 0)?.total, 2);
        Ok(())
    }

    #[test]
    fn user_round_trip_unicode_username_and_empty_hash() -> Result<()> {
        let mut database = open_memory()?;
        let user = User {
            id: "u-ü".into(),
            username: "用户✓".into(),
            role: Role::Operator,
            created_at: String::new(),
        };
        database.upsert_user(&user, "")?;
        let (found, hash) = database
            .get_user_by_username("用户✓")?
            .ok_or_else(|| StorageError::InvalidData("expected unicode user".into()))?;
        assert_eq!(found, user);
        assert_eq!(hash, "");
        assert_eq!(
            database
                .get_user("u-ü")?
                .ok_or_else(|| StorageError::InvalidData("expected user u-ü".into()))?,
            user
        );
        Ok(())
    }

    #[test]
    fn empty_string_ids_are_storable_and_distinct_from_missing() -> Result<()> {
        let mut database = open_memory()?;
        let item = sample("", "EmptyId", "Ops");
        database.upsert_service(&item)?;
        assert_eq!(service_some(&database, "")?, item);
        assert!(database.service_exists("")?);
        assert!(database.get_service(" ")?.is_none());
        assert!(!database.service_exists(" ")?);

        let created = database.upsert_resource(&UpsertResourceRequest {
            id: String::new(),
            kind: "k".into(),
            data: serde_json::json!({"v": 1}),
        })?;
        assert_eq!(created.id, "");
        assert!(database.resource_exists("")?);
        assert!(database.get_resource(" ")?.is_none());
        assert!(database.delete_resource("")?);
        assert!(!database.resource_exists("")?);
        Ok(())
    }

    #[test]
    fn empty_database_lists_and_lookups_are_exact_empty_results() -> Result<()> {
        let database = open_memory()?;
        let services = database.get_services(None, 10, 5)?;
        assert_eq!(services.total, 0);
        assert!(services.items.is_empty());
        assert_eq!((services.limit, services.offset), (10, 5));
        assert_eq!(database.get_services(Some(""), 50, 0)?.total, 0);

        let tickets = database.list_tickets(None, None, 10, 0)?;
        assert_eq!(tickets.total, 0);
        assert!(tickets.items.is_empty());
        let filtered = database.list_tickets(Some(""), Some(TicketStatus::Open), 10, 0)?;
        assert_eq!(filtered.total, 0);
        assert!(filtered.items.is_empty());

        let resources = database.list_resources(Some("absent"), 10, 0)?;
        assert_eq!(resources.total, 0);
        assert!(resources.items.is_empty());

        let users = database.list_users(10, 0)?;
        assert_eq!(users.total, 0);
        assert!(users.items.is_empty());
        assert_eq!(database.count_admins()?, 0);
        assert!(database.get_user("")?.is_none());
        assert!(database.get_user_by_username("")?.is_none());
        assert!(database.get_token_user("")?.is_none());
        assert!(database.get_service("")?.is_none());
        assert!(database.get_resource("")?.is_none());
        assert!(database.get_ticket("")?.is_none());
        Ok(())
    }

    #[test]
    fn corrupt_stored_json_and_negative_latency_are_typed_errors() -> Result<()> {
        let database = open_memory()?;
        database.conn.execute(
            "INSERT INTO service_items (id, name, category, platforms, status, latency_ms, description) VALUES ('svc-bad-json', 'X', 'Ops', 'not-json', 'healthy', 1, 'd')",
            [],
        )?;
        let err = database.get_service("svc-bad-json").unwrap_err();
        assert!(matches!(err, StorageError::Serialization(_)), "err={err:?}");
        // List path surfaces the same typed error, not a partial page.
        let err = database.get_services(None, 50, 0).unwrap_err();
        assert!(matches!(err, StorageError::Serialization(_)), "err={err:?}");

        database.conn.execute(
            "INSERT INTO service_items (id, name, category, platforms, status, latency_ms, description) VALUES ('svc-neg', 'X', 'Ops', '[]', 'healthy', -5, 'd')",
            [],
        )?;
        let err = database.get_service("svc-neg").unwrap_err();
        assert!(
            matches!(&err, StorageError::InvalidData(msg) if msg == "latency_ms out of range for service svc-neg"),
            "err={err:?}"
        );

        database.conn.execute(
            "INSERT INTO generic_resources (id, kind, data, created_at, updated_at) VALUES ('res-bad', 'k', 'not-json{', 't', 't')",
            [],
        )?;
        let err = database.get_resource("res-bad").unwrap_err();
        assert!(matches!(err, StorageError::Serialization(_)), "err={err:?}");
        let err = database.list_resources(None, 50, 0).unwrap_err();
        assert!(matches!(err, StorageError::Serialization(_)), "err={err:?}");
        Ok(())
    }

    #[test]
    fn missing_parent_corrupt_file_and_directory_paths_are_database_errors(
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        use std::fs;

        let directory = tempdir()?;
        // Missing parent directory: sqlite cannot create the file.
        let missing = directory.path().join("no-such-dir").join("db.sqlite");
        let err = match Database::new(&missing) {
            Ok(_) => return Err("expected Database error".into()),
            Err(e) => e,
        };
        assert!(
            matches!(err, StorageError::Database(_)),
            "missing-parent err={err:?}"
        );
        assert!(!missing.exists());

        // Existing directory used as the DB path.
        let err = match Database::new(directory.path()) {
            Ok(_) => return Err("expected Database error".into()),
            Err(e) => e,
        };
        assert!(
            matches!(err, StorageError::Database(_)),
            "directory err={err:?}"
        );

        // Corrupt (non-sqlite) file contents.
        let corrupt_path = directory.path().join("corrupt.db");
        fs::write(
            &corrupt_path,
            b"this is definitely not a sqlite database".repeat(16),
        )?;
        let err = match Database::new(&corrupt_path) {
            Ok(_) => return Err("expected Database error".into()),
            Err(e) => e,
        };
        assert!(
            matches!(err, StorageError::Database(_)),
            "corrupt err={err:?}"
        );
        // tempdir cleanup happens on drop.
        Ok(())
    }

    #[test]
    fn file_database_round_trips_across_reopen(
    ) -> std::result::Result<(), Box<dyn std::error::Error>> {
        let directory = tempdir()?;
        let path = directory.path().join("persist.db");
        let item = ServiceItem {
            id: "svc-persist".into(),
            name: "持久服务".into(),
            category: "Ops".into(),
            platforms: vec!["web".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 7,
            description: "跨重启".into(),
        };
        {
            let mut database = Database::new(&path)?;
            database.upsert_service(&item)?;
            database.upsert_resource(&UpsertResourceRequest {
                id: "res-persist".into(),
                kind: "doc".into(),
                data: serde_json::json!({"n": 42}),
            })?;
            database.upsert_user(&sample_user("u1", "alice"), "hash")?;
        }
        let reopened = Database::new(&path)?;
        assert_eq!(service_some(&reopened, "svc-persist")?, item);
        let resource = resource_some(&reopened, "res-persist")?;
        assert_eq!(resource.data, serde_json::json!({"n": 42}));
        assert_eq!(resource.kind, "doc");
        let (user, hash) = reopened
            .get_user_by_username("alice")?
            .ok_or_else(|| StorageError::InvalidData("expected alice".into()))?;
        assert_eq!(user, sample_user("u1", "alice"));
        assert_eq!(hash, "hash");
        assert_eq!(reopened.get_services(None, 50, 0)?.total, 1);
        Ok(())
    }

    #[test]
    fn round27_two_database_instances_same_file_sequential_writes_visible() -> Result<()> {
        let directory = tempdir().unwrap();
        let path = directory.path().join("dual.db");
        let mut a = Database::new(&path)?;
        let mut b = Database::new(&path)?;
        a.upsert_service(&sample("svc-a", "From A", "Ops"))?;
        assert_eq!(service_some(&b, "svc-a")?.name, "From A");
        b.upsert_service(&sample("svc-b", "From B", "Ops"))?;
        assert_eq!(service_some(&a, "svc-b")?.name, "From B");
        // Same-id overwrite via other instance is visible back, no duplicate.
        b.upsert_service(&sample("svc-a", "From B v2", "Ops"))?;
        assert_eq!(service_some(&a, "svc-a")?.name, "From B v2");
        assert_eq!(a.get_services(None, 50, 0)?.total, 2);
        assert_eq!(b.get_services(None, 50, 0)?.total, 2);
        a.upsert_user(&sample_user("u1", "alice"), "h1")?;
        match b.get_user_by_username("alice")? {
            Some((user, hash)) => {
                assert_eq!(user.id, "u1");
                assert_eq!(hash, "h1");
            }
            None => return Err(StorageError::InvalidData("dual: user missing".into())),
        }
        Ok(())
    }

    #[test]
    fn round27_migrates_v3_database_preserving_rows_to_v7_v8() -> Result<()> {
        let directory = tempdir().unwrap();
        let path = directory.path().join("v3.db");
        {
            let conn = Connection::open(&path)?;
            conn.execute_batch(
                "CREATE TABLE service_items (id TEXT PRIMARY KEY, name TEXT NOT NULL, category TEXT NOT NULL, platforms TEXT NOT NULL, status TEXT NOT NULL, latency_ms INTEGER NOT NULL, description TEXT NOT NULL);\
                 CREATE TABLE service_tickets (ticket_id TEXT PRIMARY KEY, service_id TEXT NOT NULL, status TEXT NOT NULL, payload TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY (service_id) REFERENCES service_items (id) ON UPDATE CASCADE ON DELETE RESTRICT);\
                 CREATE INDEX idx_service_tickets_created ON service_tickets (created_at DESC, ticket_id);\
                 INSERT INTO service_items VALUES ('svc-1','Auth','Security','[\"web\"]','healthy',12,'legacy');\
                 INSERT INTO service_tickets VALUES ('t1','svc-1','open','payload-3','2026-01-01T00:00:00.000Z');\
                 PRAGMA user_version = 3;",
            )?;
        }
        let mut db = Database::new(&path)?;
        let version: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        assert_eq!(version, 8);
        assert_eq!(service_some(&db, "svc-1")?.name, "Auth");
        match db.get_ticket("t1")? {
            Some(t) => {
                assert_eq!(t.payload, "payload-3");
                assert_eq!(t.service_id, "svc-1");
            }
            None => return Err(StorageError::InvalidData("v3 ticket lost".into())),
        }
        // Post-migration tables from v5/v6 exist and are usable.
        db.upsert_user(&sample_user("u1", "alice"), "h")?;
        assert!(db.get_user_by_username("alice")?.is_some());
        assert_eq!(db.get_services(None, 50, 0)?.total, 1);
        Ok(())
    }

    #[test]
    fn round27_reopen_current_version_is_noop_and_preserves_rows() -> Result<()> {
        let directory = tempdir().unwrap();
        let path = directory.path().join("current.db");
        {
            let mut db = Database::new(&path)?;
            db.upsert_service(&sample("svc-1", "Auth", "Security"))?;
            db.insert_ticket(&ServiceTicket {
                ticket_id: "t1".into(),
                service_id: "svc-1".into(),
                status: TicketStatus::Open,
                payload: "p".into(),
                created_at: String::new(),
            })?;
        }
        let db = Database::new(&path)?;
        let version: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        assert_eq!(version, 8);
        assert_eq!(db.get_services(None, 50, 0)?.total, 1);
        assert!(db.get_ticket("t1")?.is_some());
        // get_services category-filtered pagination echoes exactly.
        let page = db.get_services(Some("Security"), 0, 99)?;
        assert_eq!(page.total, 1);
        assert!(page.items.is_empty());
        assert_eq!((page.limit, page.offset), (0, 99));
        let miss = db.get_services(Some("security"), 50, 0)?;
        assert_eq!(miss.total, 0);
        Ok(())
    }

    // ---- v8 workspace-sync 专用表迁移专项 ----

    /// 构造停在 v7 的文件库并塞入一行 workspace-sync（及一行他资源作对照）。
    fn v7_db_with_workspace_sync(path: &Path, data: &str) -> Result<()> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "CREATE TABLE generic_resources (
                 id TEXT PRIMARY KEY, kind TEXT NOT NULL, data TEXT NOT NULL,
                 created_at TEXT NOT NULL, updated_at TEXT NOT NULL);
             PRAGMA user_version = 7;",
        )?;
        conn.execute(
            "INSERT INTO generic_resources (id, kind, data, created_at, updated_at) \
             VALUES ('workspace-sync', 'workspace', ?1, \
                     '2026-01-01T00:00:00.000Z', '2026-01-02T00:00:00.000Z')",
            params![data],
        )?;
        conn.execute(
            "INSERT INTO generic_resources (id, kind, data, created_at, updated_at) \
             VALUES ('other', 'note', '{\"v\":9}', \
                     '2026-01-01T00:00:00.000Z', '2026-01-01T00:00:00.000Z')",
            [],
        )?;
        Ok(())
    }

    #[test]
    fn v8_migrates_workspace_sync_row_and_deletes_generic() -> Result<()> {
        let directory = tempdir().unwrap();
        let path = directory.path().join("v8.db");
        v7_db_with_workspace_sync(&path, "{\"instances\": 42}")?;
        let db = Database::new(&path)?;
        // 专用表值精确（含迁移保留的 created_at/updated_at），通用行已删，他资源不变。
        let state = db.get_workspace_sync()?.expect("migrated state");
        assert_eq!(state.instances, 42);
        assert_eq!(state.created_at, "2026-01-01T00:00:00.000Z");
        assert_eq!(state.updated_at, "2026-01-02T00:00:00.000Z");
        assert!(db.get_resource("workspace-sync")?.is_none());
        assert_eq!(
            db.get_resource("other")?.unwrap().data,
            serde_json::json!({"v": 9})
        );
        let version: i64 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        assert_eq!(version, 8);
        drop(db);
        // 重开 noop：值与通用行状态都不变。
        let db = Database::new(&path)?;
        let state = db.get_workspace_sync()?.expect("reopened state");
        assert_eq!(state.instances, 42);
        assert_eq!(state.created_at, "2026-01-01T00:00:00.000Z");
        assert!(db.get_resource("workspace-sync")?.is_none());
        Ok(())
    }

    #[test]
    fn v8_no_row_database_get_workspace_sync_is_none() -> Result<()> {
        let mut db = Database::new(":memory:")?;
        assert!(db.get_workspace_sync()?.is_none());
        // 仅建表无迁入行：set 首次写入后可读，created_at 保首次。
        db.set_workspace_sync(5)?;
        let first = db.get_workspace_sync()?.expect("state after set");
        assert_eq!(first.instances, 5);
        assert!(!first.created_at.is_empty());
        db.set_workspace_sync(0)?;
        let second = db.get_workspace_sync()?.expect("state after reset");
        assert_eq!(second.instances, 0);
        assert_eq!(second.created_at, first.created_at);
        Ok(())
    }

    #[test]
    fn v8_illegal_instances_migrate_to_zero_and_u32_max_round_trips() -> Result<()> {
        for data in [
            "not-json{",
            "{\"instances\":\"x\"}",
            "{\"instances\":-1}",
            "{\"instances\":4294967296}",
            "{\"instances\":1.5}",
            "{}",
            "null",
        ] {
            let directory = tempdir().unwrap();
            let path = directory.path().join("v8bad.db");
            v7_db_with_workspace_sync(&path, data)?;
            let db = Database::new(&path)?;
            let state = db.get_workspace_sync()?.expect("migrated state");
            assert_eq!(state.instances, 0, "data={data}");
            assert!(db.get_resource("workspace-sync")?.is_none(), "data={data}");
        }
        let mut db = Database::new(":memory:")?;
        db.set_workspace_sync(u32::MAX)?;
        assert_eq!(db.get_workspace_sync()?.unwrap().instances, u32::MAX);
        db.set_workspace_sync(0)?;
        assert_eq!(db.get_workspace_sync()?.unwrap().instances, 0);
        Ok(())
    }
}
