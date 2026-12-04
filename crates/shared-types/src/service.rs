use crate::status::ServiceStatus;
use serde::{Deserialize, Serialize};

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

#[cfg(test)]
mod tests {
    use super::*;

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
}
