use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

pub const DEFAULT_PAGE_LIMIT: u32 = 50;
pub const MAX_PAGE_LIMIT: u32 = 100;

/// Health status of a registered service.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ServiceStatus {
    Healthy,
    Degraded,
    Down,
    #[default]
    Unknown,
}

impl ServiceStatus {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Down => "down",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for ServiceStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for ServiceStatus {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "healthy" => Ok(Self::Healthy),
            "degraded" => Ok(Self::Degraded),
            "down" => Ok(Self::Down),
            "unknown" => Ok(Self::Unknown),
            _ => Err(()),
        }
    }
}

/// Lifecycle status of a service ticket.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    #[default]
    Open,
    InProgress,
    Resolved,
    Closed,
}

impl TicketStatus {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::InProgress => "in_progress",
            Self::Resolved => "resolved",
            Self::Closed => "closed",
        }
    }

    /// Whether a ticket may move from `self` to `next`.
    ///
    /// `Closed` is terminal, and updates to the current status are handled
    /// idempotently by the engine before this check runs.
    pub const fn can_transition_to(&self, next: Self) -> bool {
        match self {
            Self::Open => matches!(next, Self::InProgress | Self::Closed),
            Self::InProgress => matches!(next, Self::Resolved | Self::Closed),
            Self::Resolved => matches!(next, Self::Closed),
            Self::Closed => false,
        }
    }
}

impl fmt::Display for TicketStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for TicketStatus {
    type Err = ();

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().replace('-', "_").as_str() {
            "open" => Ok(Self::Open),
            "in_progress" => Ok(Self::InProgress),
            "resolved" => Ok(Self::Resolved),
            "closed" => Ok(Self::Closed),
            _ => Err(()),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ServiceItem {
    pub id: String,
    pub name: String,
    pub category: String,
    pub platforms: Vec<String>,
    pub status: ServiceStatus,
    pub latency_ms: u32,
    pub description: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct ServiceTicket {
    pub ticket_id: String,
    pub service_id: String,
    pub status: TicketStatus,
    pub payload: String,
    pub created_at: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct CreateTicketRequest {
    pub service_id: String,
    pub payload: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct UpdateTicketStatusRequest {
    pub status: TicketStatus,
}

/// A paginated collection returned by list endpoints.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
}

/// A domain-agnostic resource record.
///
/// Any business entity can be modelled as a `GenericResource`: the `kind`
/// selects the entity type (for example `user`, `order`, `article`) and
/// `data` carries an arbitrary JSON payload. This keeps the foundation free of
/// any specific domain while still offering a ready-to-use persistence and API
/// path for new applications.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct GenericResource {
    pub id: String,
    pub kind: String,
    pub data: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

/// Request body used to create or replace a [`GenericResource`].
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct UpsertResourceRequest {
    pub id: String,
    pub kind: String,
    pub data: serde_json::Value,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_status_serializes_as_lowercase() {
        assert_eq!(
            serde_json::to_string(&ServiceStatus::Degraded).unwrap(),
            "\"degraded\""
        );
    }

    #[test]
    fn service_status_parses_case_insensitively() {
        assert_eq!(
            "Healthy".parse::<ServiceStatus>(),
            Ok(ServiceStatus::Healthy)
        );
        assert!("bogus".parse::<ServiceStatus>().is_err());
    }

    #[test]
    fn ticket_status_uses_snake_case() {
        assert_eq!(
            serde_json::to_string(&TicketStatus::InProgress).unwrap(),
            "\"in_progress\""
        );
        assert_eq!(
            "in-progress".parse::<TicketStatus>(),
            Ok(TicketStatus::InProgress)
        );
        assert!("bogus".parse::<TicketStatus>().is_err());
    }

    #[test]
    fn ticket_status_transitions_follow_the_lifecycle() {
        assert!(TicketStatus::Open.can_transition_to(TicketStatus::InProgress));
        assert!(TicketStatus::Open.can_transition_to(TicketStatus::Closed));
        assert!(!TicketStatus::Open.can_transition_to(TicketStatus::Resolved));

        assert!(TicketStatus::InProgress.can_transition_to(TicketStatus::Resolved));
        assert!(TicketStatus::InProgress.can_transition_to(TicketStatus::Closed));
        assert!(!TicketStatus::InProgress.can_transition_to(TicketStatus::Open));

        assert!(TicketStatus::Resolved.can_transition_to(TicketStatus::Closed));
        assert!(!TicketStatus::Resolved.can_transition_to(TicketStatus::Open));

        for next in [
            TicketStatus::Open,
            TicketStatus::InProgress,
            TicketStatus::Resolved,
            TicketStatus::Closed,
        ] {
            assert!(!TicketStatus::Closed.can_transition_to(next));
        }
    }

    #[test]
    fn service_item_round_trips_through_json() {
        let item = ServiceItem {
            id: "svc-1".into(),
            name: "Auth".into(),
            category: "Security".into(),
            platforms: vec!["web".into(), "desktop".into()],
            status: ServiceStatus::Healthy,
            latency_ms: 12,
            description: "Authentication".into(),
        };
        let json = serde_json::to_string(&item).unwrap();
        assert_eq!(serde_json::from_str::<ServiceItem>(&json).unwrap(), item);
    }

    #[test]
    fn ticket_round_trips_through_json() {
        let ticket = ServiceTicket {
            ticket_id: "ticket-1".into(),
            service_id: "svc-1".into(),
            status: TicketStatus::Open,
            payload: "please investigate".into(),
            created_at: "2026-01-01T00:00:00.000Z".into(),
        };
        let json = serde_json::to_string(&ticket).unwrap();
        assert!(!json.contains("tenant_id"));
        assert_eq!(
            serde_json::from_str::<ServiceTicket>(&json).unwrap(),
            ticket
        );
    }

    #[test]
    fn page_round_trips_through_json() {
        let page = Page {
            items: vec![1_u32, 2, 3],
            total: 10,
            limit: 3,
            offset: 0,
        };
        let json = serde_json::to_string(&page).unwrap();
        assert_eq!(serde_json::from_str::<Page<u32>>(&json).unwrap(), page);
    }
}
