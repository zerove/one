use rusqlite::{params, types::Value, Connection, OptionalExtension};
use shared_types::{
    GenericResource, Page, ServiceItem, ServiceStatus, ServiceTicket, TicketStatus,
    UpsertResourceRequest,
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
];

const SERVICE_COLUMNS: &str = "id, name, category, platforms, status, latency_ms, description";
const TICKET_COLUMNS: &str = "ticket_id, service_id, status, payload, created_at";
const RESOURCE_COLUMNS: &str = "id, kind, data, created_at, updated_at";

type ServiceRow = (String, String, String, String, String, i64, String);
type TicketRow = (String, String, String, String, String);
type ResourceRow = (String, String, String, String, String);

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

fn migrate(conn: &mut Connection) -> Result<()> {
    let mut current: i64 = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    for (version, sql) in MIGRATIONS {
        if *version <= current {
            continue;
        }
        let transaction = conn.transaction()?;
        transaction.execute_batch(sql)?;
        transaction.pragma_update(None, "user_version", *version)?;
        transaction.commit()?;
        current = *version;
    }

    Ok(())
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
        assert_eq!(version, 5);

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
        assert_eq!(version, 5);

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
        assert_eq!(version, 5);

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

    fn explain_plan(conn: &Connection, sql: &str, values: &[Value]) -> Vec<String> {
        let mut statement = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
        statement
            .query_map(rusqlite::params_from_iter(values.iter()), |row| row.get(3))
            .unwrap()
            .collect::<rusqlite::Result<Vec<String>>>()
            .unwrap()
    }
}
