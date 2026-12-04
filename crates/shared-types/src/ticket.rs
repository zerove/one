use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// 工单生命周期状态。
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

    /// 判断工单能否从 `self` 流转到 `next`。
    ///
    /// `Closed` 是终态；对当前状态的幂等更新由引擎在该检查之前处理。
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
