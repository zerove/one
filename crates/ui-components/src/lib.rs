use dioxus::prelude::*;
use shared_types::{ServiceStatus, TicketStatus};

/// Small presentational badge shared by every platform renderer.
#[component]
pub fn StatusBadge(status: ServiceStatus) -> Element {
    let modifier = status.as_str();
    let label = status.to_string();
    rsx! {
        span { class: "badge badge-{modifier}", "{label}" }
    }
}

#[component]
pub fn TicketStatusBadge(status: TicketStatus) -> Element {
    let modifier = status.as_str();
    let label = status.to_string();
    rsx! {
        span { class: "badge badge-{modifier}", "{label}" }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_status_badge_mapping() {
        assert_eq!(ServiceStatus::Healthy.as_str(), "healthy");
        assert_eq!(ServiceStatus::Degraded.as_str(), "degraded");
        assert_eq!(ServiceStatus::Down.as_str(), "down");
        assert_eq!(ServiceStatus::Unknown.as_str(), "unknown");

        assert_eq!(TicketStatus::Open.as_str(), "open");
        assert_eq!(TicketStatus::InProgress.as_str(), "in_progress");
        assert_eq!(TicketStatus::Resolved.as_str(), "resolved");
        assert_eq!(TicketStatus::Closed.as_str(), "closed");
    }
}
