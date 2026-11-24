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
