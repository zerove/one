use shared_types::{
    CreateTicketRequest, GenericResource, Page, ServiceItem, ServiceTicket, TicketStatus,
    UpsertResourceRequest, DEFAULT_PAGE_LIMIT, MAX_PAGE_LIMIT,
};
use std::collections::HashSet;
use std::path::Path;
use storage_db::{Database, StorageError};

const MAX_ID_CHARS: usize = 64;
const MAX_NAME_CHARS: usize = 120;
const MAX_CATEGORY_CHARS: usize = 60;
const MAX_DESCRIPTION_CHARS: usize = 2048;
const MAX_PLATFORMS: usize = 8;
const MAX_PLATFORM_CHARS: usize = 32;
const MAX_RESOURCE_KIND_CHARS: usize = 64;
const MAX_RESOURCE_DATA_CHARS: usize = 65_536;

#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    #[error(transparent)]
    Storage(#[from] StorageError),
    #[error("invalid service: {0}")]
    Validation(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    Conflict(String),
}

pub struct CoreEngine {
    db: Database,
}

impl CoreEngine {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, EngineError> {
        let db = Database::new(path)?;
        Ok(Self { db })
    }

    pub fn get_services(
        &self,
        category: Option<&str>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Page<ServiceItem>, EngineError> {
        let (limit, offset) = pagination(limit, offset)?;
        Ok(self.db.get_services(category, limit, offset)?)
    }

    pub fn register_service(&mut self, item: &ServiceItem) -> Result<bool, EngineError> {
        validate_service(item)?;
        let created = !self.db.service_exists(&item.id)?;
        self.db.upsert_service(item)?;
        Ok(created)
    }

    pub fn get_service(&self, service_id: &str) -> Result<ServiceItem, EngineError> {
        self.db
            .get_service(service_id)?
            .ok_or_else(|| EngineError::NotFound(format!("service not found: {service_id}")))
    }

    pub fn create_ticket(
        &mut self,
        request: &CreateTicketRequest,
    ) -> Result<ServiceTicket, EngineError> {
        validate_ticket_request(request)?;
        if !self.db.service_exists(&request.service_id)? {
            return Err(EngineError::NotFound(format!(
                "service not found: {}",
                request.service_id
            )));
        }

        let ticket = ServiceTicket {
            ticket_id: uuid::Uuid::new_v4().to_string(),
            service_id: request.service_id.clone(),
            status: TicketStatus::Open,
            payload: request.payload.clone(),
            created_at: String::new(),
        };
        self.db.insert_ticket(&ticket)?;
        self.db
            .get_ticket(&ticket.ticket_id)?
            .ok_or_else(|| EngineError::NotFound(format!("ticket not found: {}", ticket.ticket_id)))
    }

    pub fn get_ticket(&self, ticket_id: &str) -> Result<ServiceTicket, EngineError> {
        self.db
            .get_ticket(ticket_id)?
            .ok_or_else(|| EngineError::NotFound(format!("ticket not found: {ticket_id}")))
    }

    pub fn list_tickets(
        &self,
        service_id: Option<&str>,
        status: Option<TicketStatus>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Page<ServiceTicket>, EngineError> {
        let (limit, offset) = pagination(limit, offset)?;
        Ok(self.db.list_tickets(service_id, status, limit, offset)?)
    }

    pub fn update_ticket_status(
        &mut self,
        ticket_id: &str,
        status: TicketStatus,
    ) -> Result<ServiceTicket, EngineError> {
        let current = self.get_ticket(ticket_id)?;
        if current.status == status {
            return Ok(current);
        }
        if !current.status.can_transition_to(status) {
            return Err(EngineError::Conflict(format!(
                "cannot transition ticket {ticket_id} from {} to {status}",
                current.status
            )));
        }

        self.db.update_ticket_status(ticket_id, status)?;
        self.get_ticket(ticket_id)
    }

    pub fn upsert_resource(
        &mut self,
        request: &UpsertResourceRequest,
    ) -> Result<GenericResource, EngineError> {
        validate_resource_request(request)?;
        Ok(self.db.upsert_resource(request)?)
    }

    pub fn get_resource(&self, id: &str) -> Result<GenericResource, EngineError> {
        self.db
            .get_resource(id)?
            .ok_or_else(|| EngineError::NotFound(format!("resource not found: {id}")))
    }

    pub fn list_resources(
        &self,
        kind: Option<&str>,
        limit: Option<u32>,
        offset: Option<u32>,
    ) -> Result<Page<GenericResource>, EngineError> {
        let (limit, offset) = pagination(limit, offset)?;
        Ok(self.db.list_resources(kind, limit, offset)?)
    }

    pub fn delete_resource(&mut self, id: &str) -> Result<(), EngineError> {
        if self.db.delete_resource(id)? {
            Ok(())
        } else {
            Err(EngineError::NotFound(format!("resource not found: {id}")))
        }
    }
}

fn pagination(limit: Option<u32>, offset: Option<u32>) -> Result<(u32, u32), EngineError> {
    let limit = limit.unwrap_or(DEFAULT_PAGE_LIMIT);
    if limit == 0 || limit > MAX_PAGE_LIMIT {
        return Err(EngineError::Validation(format!(
            "limit must be between 1 and {MAX_PAGE_LIMIT}"
        )));
    }
    Ok((limit, offset.unwrap_or(0)))
}

fn validate_service(item: &ServiceItem) -> Result<(), EngineError> {
    validate_text("id", &item.id, MAX_ID_CHARS)?;
    validate_text("name", &item.name, MAX_NAME_CHARS)?;
    validate_text("category", &item.category, MAX_CATEGORY_CHARS)?;
    validate_text("description", &item.description, MAX_DESCRIPTION_CHARS)?;

    if item.platforms.is_empty() {
        return Err(EngineError::Validation(
            "at least one platform is required".into(),
        ));
    }
    if item.platforms.len() > MAX_PLATFORMS {
        return Err(EngineError::Validation(format!(
            "at most {MAX_PLATFORMS} platforms are allowed"
        )));
    }

    let mut seen = HashSet::new();
    for platform in &item.platforms {
        validate_text("platform", platform, MAX_PLATFORM_CHARS)?;
        if !seen.insert(platform.trim().to_ascii_lowercase()) {
            return Err(EngineError::Validation(format!(
                "duplicate platform: {platform}"
            )));
        }
    }

    if item.latency_ms > 600_000 {
        return Err(EngineError::Validation(
            "latency_ms must be at most 600000".into(),
        ));
    }
    Ok(())
}

fn validate_text(field: &str, value: &str, max_chars: usize) -> Result<(), EngineError> {
    if value.trim().is_empty() {
        return Err(EngineError::Validation(format!(
            "{field} must not be empty"
        )));
    }
    if value.chars().count() > max_chars {
        return Err(EngineError::Validation(format!(
            "{field} must be at most {max_chars} characters"
        )));
    }
    Ok(())
}

fn validate_ticket_request(request: &CreateTicketRequest) -> Result<(), EngineError> {
    if request.service_id.trim().is_empty() {
        return Err(EngineError::Validation(
            "service_id must not be empty".into(),
        ));
    }
    if request.payload.trim().is_empty() {
        return Err(EngineError::Validation("payload must not be empty".into()));
    }
    if request.payload.chars().count() > 4096 {
        return Err(EngineError::Validation(
            "payload must be at most 4096 characters".into(),
        ));
    }
    Ok(())
}

fn validate_resource_request(request: &UpsertResourceRequest) -> Result<(), EngineError> {
    validate_text("id", &request.id, MAX_ID_CHARS)?;
    validate_text("kind", &request.kind, MAX_RESOURCE_KIND_CHARS)?;

    let data_len = serde_json::to_string(&request.data)
        .map_err(|error| EngineError::Validation(format!("data is not serializable: {error}")))?
        .chars()
        .count();
    if data_len > MAX_RESOURCE_DATA_CHARS {
        return Err(EngineError::Validation(format!(
            "data must be at most {MAX_RESOURCE_DATA_CHARS} characters"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared_types::ServiceStatus;

    fn sample(id: &str) -> ServiceItem {
        ServiceItem {
            id: id.into(),
            name: "Auth".into(),
            category: "Security".into(),
            platforms: vec!["web".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 12,
            description: "Authentication".into(),
        }
    }

    fn ticket_request(service_id: &str) -> CreateTicketRequest {
        CreateTicketRequest {
            service_id: service_id.into(),
            payload: "please investigate".into(),
        }
    }

    #[test]
    fn registers_and_filters_services() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        engine.register_service(&sample("svc-2")).unwrap();

        let all = engine.get_services(None, None, None).unwrap();
        assert_eq!(all.total, 2);
        assert_eq!(all.items.len(), 2);
        assert_eq!(all.limit, DEFAULT_PAGE_LIMIT);

        assert_eq!(
            engine
                .get_services(Some("Security"), None, None)
                .unwrap()
                .total,
            2
        );
        assert_eq!(
            engine
                .get_services(Some("Finance"), None, None)
                .unwrap()
                .total,
            0
        );
    }

    #[test]
    fn paginates_services() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        for index in 0..3 {
            engine
                .register_service(&sample(&format!("svc-{index}")))
                .unwrap();
        }

        let first = engine.get_services(None, Some(2), None).unwrap();
        assert_eq!(first.total, 3);
        assert_eq!(first.items.len(), 2);
        assert_eq!(first.limit, 2);
        assert_eq!(first.offset, 0);

        let second = engine.get_services(None, Some(2), Some(2)).unwrap();
        assert_eq!(second.total, 3);
        assert_eq!(second.items.len(), 1);
        assert_eq!(second.offset, 2);
    }

    #[test]
    fn rejects_invalid_services() {
        let mut engine = CoreEngine::new(":memory:").unwrap();

        let mut item = sample("svc-1");
        item.id.clear();
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));

        let mut item = sample("svc-2");
        item.platforms.clear();
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));

        let mut item = sample("svc-3");
        item.platforms = vec!["web".into(), "Web".into()];
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));

        let mut item = sample("svc-4");
        item.name = "x".repeat(MAX_NAME_CHARS + 1);
        assert!(matches!(
            engine.register_service(&item),
            Err(EngineError::Validation(_))
        ));
    }

    #[test]
    fn rejects_out_of_range_pagination() {
        let engine = CoreEngine::new(":memory:").unwrap();
        assert!(matches!(
            engine.get_services(None, Some(0), None),
            Err(EngineError::Validation(_))
        ));
        assert!(matches!(
            engine.get_services(None, Some(MAX_PAGE_LIMIT + 1), None),
            Err(EngineError::Validation(_))
        ));
    }

    #[test]
    fn registering_the_same_id_updates_it() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let created = engine.register_service(&sample("svc-1")).unwrap();
        assert!(created);

        let mut updated = sample("svc-1");
        updated.name = "Auth v2".into();
        updated.status = ServiceStatus::Degraded;
        let created_again = engine.register_service(&updated).unwrap();
        assert!(!created_again);

        let services = engine.get_services(None, None, None).unwrap();
        assert_eq!(services.total, 1);
        assert_eq!(services.items[0].name, "Auth v2");
        assert_eq!(services.items[0].status, ServiceStatus::Degraded);
    }

    #[test]
    fn creates_and_lists_tickets() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();

        let ticket = engine.create_ticket(&ticket_request("svc-1")).unwrap();
        assert!(!ticket.ticket_id.is_empty());
        assert_eq!(ticket.status, TicketStatus::Open);
        assert_eq!(ticket.service_id, "svc-1");
        assert!(!ticket.created_at.is_empty());

        let page = engine
            .list_tickets(Some("svc-1"), None, None, None)
            .unwrap();
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].ticket_id, ticket.ticket_id);

        let other = engine
            .list_tickets(Some("svc-2"), None, None, None)
            .unwrap();
        assert_eq!(other.total, 0);
    }

    #[test]
    fn rejects_ticket_for_missing_service() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        assert!(matches!(
            engine.create_ticket(&ticket_request("missing")),
            Err(EngineError::NotFound(_))
        ));
    }

    #[test]
    fn rejects_invalid_ticket_request() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();

        let mut request = ticket_request("svc-1");
        request.service_id.clear();
        assert!(matches!(
            engine.create_ticket(&request),
            Err(EngineError::Validation(_))
        ));

        let mut request = ticket_request("svc-1");
        request.payload.clear();
        assert!(matches!(
            engine.create_ticket(&request),
            Err(EngineError::Validation(_))
        ));
    }

    #[test]
    fn enforces_ticket_status_transitions() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        let ticket = engine.create_ticket(&ticket_request("svc-1")).unwrap();

        let in_progress = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::InProgress)
            .unwrap();
        assert_eq!(in_progress.status, TicketStatus::InProgress);

        assert!(matches!(
            engine.update_ticket_status(&ticket.ticket_id, TicketStatus::Open),
            Err(EngineError::Conflict(_))
        ));

        let resolved = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Resolved)
            .unwrap();
        assert_eq!(resolved.status, TicketStatus::Resolved);

        let closed = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Closed)
            .unwrap();
        assert_eq!(closed.status, TicketStatus::Closed);

        assert!(matches!(
            engine.update_ticket_status(&ticket.ticket_id, TicketStatus::Open),
            Err(EngineError::Conflict(_))
        ));
    }

    #[test]
    fn updating_to_the_same_status_is_idempotent() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        engine.register_service(&sample("svc-1")).unwrap();
        let ticket = engine.create_ticket(&ticket_request("svc-1")).unwrap();

        let again = engine
            .update_ticket_status(&ticket.ticket_id, TicketStatus::Open)
            .unwrap();
        assert_eq!(again, ticket);
    }

    #[test]
    fn missing_ticket_updates_return_not_found() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        assert!(matches!(
            engine.update_ticket_status("missing", TicketStatus::Closed),
            Err(EngineError::NotFound(_))
        ));
    }

    #[test]
    fn manages_generic_resources() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let resource = engine
            .upsert_resource(&UpsertResourceRequest {
                id: "res-1".into(),
                kind: "article".into(),
                data: serde_json::json!({ "title": "Test Article" }),
            })
            .unwrap();
        assert_eq!(resource.kind, "article");

        let fetched = engine.get_resource("res-1").unwrap();
        assert_eq!(fetched, resource);

        let list = engine.list_resources(Some("article"), None, None).unwrap();
        assert_eq!(list.total, 1);
        assert_eq!(list.items[0].id, "res-1");

        engine.delete_resource("res-1").unwrap();
        assert!(matches!(
            engine.get_resource("res-1"),
            Err(EngineError::NotFound(_))
        ));
    }

    #[test]
    fn rejects_invalid_resource_request() {
        let mut engine = CoreEngine::new(":memory:").unwrap();
        let request = UpsertResourceRequest {
            id: String::new(),
            kind: "article".into(),
            data: serde_json::json!({}),
        };
        assert!(matches!(
            engine.upsert_resource(&request),
            Err(EngineError::Validation(_))
        ));
    }
}
