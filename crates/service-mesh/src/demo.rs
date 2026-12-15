#[cfg(feature = "demo")]
use shared_types::{ServiceItem, ServiceStatus, ServiceTicket, TicketStatus};

#[cfg(feature = "demo")]
pub fn demo_services() -> Vec<ServiceItem> {
    vec![
        ServiceItem {
            id: "svc-auth".into(),
            name: "Auth Service (Demo)".into(),
            category: "Security".into(),
            platforms: vec!["web".into(), "desktop".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 12,
            description: "Authentication and authorization service running in demo mode.".into(),
        },
        ServiceItem {
            id: "svc-payments".into(),
            name: "Payment Gateway (Demo)".into(),
            category: "Finance".into(),
            platforms: vec!["mobile".into(), "desktop".into()],
            status: ServiceStatus::Degraded,
            latency_ms: 240,
            description: "Handles secure transactions with local demo data.".into(),
        },
        ServiceItem {
            id: "svc-notifications".into(),
            name: "Notification Engine (Demo)".into(),
            category: "Messaging".into(),
            platforms: vec!["web".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 45,
            description: "Dispatches push notifications and alerts.".into(),
        },
    ]
}

#[cfg(feature = "demo")]
pub fn demo_tickets() -> Vec<ServiceTicket> {
    vec![
        ServiceTicket {
            ticket_id: "demo-ticket-1".into(),
            service_id: "svc-auth".into(),
            status: TicketStatus::Resolved,
            payload: "Demo ticket: investigate login latency.".into(),
            created_at: "2026-11-20T08:00:00.000Z".into(),
        },
        ServiceTicket {
            ticket_id: "demo-ticket-2".into(),
            service_id: "svc-payments".into(),
            status: TicketStatus::InProgress,
            payload: "Demo ticket: check transaction settlement.".into(),
            created_at: "2026-11-21T09:30:00.000Z".into(),
        },
        ServiceTicket {
            ticket_id: "demo-ticket-3".into(),
            service_id: "svc-notifications".into(),
            status: TicketStatus::Open,
            payload: "Demo ticket: send outage notice.".into(),
            created_at: "2026-11-22T10:15:00.000Z".into(),
        },
    ]
}

#[cfg(feature = "demo")]
fn page<T: Clone>(items: Vec<T>, limit: u32, offset: u32) -> shared_types::Page<T> {
    shared_types::Page {
        total: items.len() as u64,
        items: items
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
            .collect(),
        limit,
        offset,
    }
}

#[cfg(feature = "demo")]
pub fn demo_page(offset: u32, limit: u32) -> shared_types::Page<ServiceItem> {
    page(demo_services(), limit, offset)
}

#[cfg(feature = "demo")]
pub fn demo_tickets_page(offset: u32, limit: u32) -> shared_types::Page<ServiceTicket> {
    page(demo_tickets(), limit, offset)
}
