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

#[cfg(test)]
mod boundary_tests {
    use super::*;

    fn ser<T: serde::Serialize>(v: &T) -> Result<String, String> {
        serde_json::to_string(v).map_err(|e| e.to_string())
    }
    fn de<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    fn item() -> ServiceItem {
        ServiceItem {
            id: "svc-1".into(),
            name: "Auth".into(),
            category: "Security".into(),
            platforms: vec!["web".into(), "desktop".into()],
            status: crate::ServiceStatus::Healthy,
            latency_ms: 12,
            description: "Authentication".into(),
        }
    }

    #[test]
    fn exact_json_including_empty_platforms_and_latency_bounds() {
        assert_eq!(ser(&item()), Ok(r#"{"id":"svc-1","name":"Auth","category":"Security","platforms":["web","desktop"],"status":"healthy","latency_ms":12,"description":"Authentication"}"#.to_string()));
        assert_eq!(
            de::<ServiceItem>(
                r#"{"id":"svc-1","name":"Auth","category":"Security","platforms":["web","desktop"],"status":"healthy","latency_ms":12,"description":"Authentication"}"#
            ),
            Ok(item())
        );
        let zero = ServiceItem {
            platforms: vec![],
            latency_ms: 0,
            status: crate::ServiceStatus::Unknown,
            ..item()
        };
        assert_eq!(ser(&zero), Ok(r#"{"id":"svc-1","name":"Auth","category":"Security","platforms":[],"status":"unknown","latency_ms":0,"description":"Authentication"}"#.to_string()));
        let max = ServiceItem {
            latency_ms: u32::MAX,
            ..item()
        };
        assert_eq!(ser(&max), Ok(r#"{"id":"svc-1","name":"Auth","category":"Security","platforms":["web","desktop"],"status":"healthy","latency_ms":4294967295,"description":"Authentication"}"#.to_string()));
        assert_eq!(
            de::<ServiceItem>(
                r#"{"id":"svc-1","name":"Auth","category":"Security","platforms":["web","desktop"],"status":"healthy","latency_ms":4294967295,"description":"Authentication"}"#
            ),
            Ok(max)
        );
    }

    #[test]
    fn missing_type_unknown_status_and_extra_fields() {
        for (json, frag) in [
            (
                r#"{"name":"Auth","category":"Security","platforms":[],"status":"healthy","latency_ms":1,"description":"d"}"#,
                "missing field `id`",
            ),
            (
                r#"{"id":"s","name":"Auth","category":"Security","status":"healthy","latency_ms":1,"description":"d"}"#,
                "missing field `platforms`",
            ),
            (
                r#"{"id":"s","name":"Auth","category":"Security","platforms":[],"latency_ms":1,"description":"d"}"#,
                "missing field `status`",
            ),
            (
                r#"{"id":"s","name":"Auth","category":"Security","platforms":[],"status":"healthy","description":"d"}"#,
                "missing field `latency_ms`",
            ),
        ] {
            match de::<ServiceItem>(json) {
                Ok(_) => assert!(false, "{json}"),
                Err(e) => assert!(e.to_string().contains(frag), "{e}"),
            }
        }
        match de::<ServiceItem>(r#"{"id":"s","name":"n","category":"c","platforms":[],"status":"bogus","latency_ms":1,"description":"d"}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(e.to_string().contains("unknown variant `bogus`, expected one of `healthy`, `degraded`, `down`, `unknown`"), "{e}"),
        }
        match de::<ServiceItem>(
            r#"{"id":"s","name":"n","category":"c","platforms":[],"status":"healthy","latency_ms":-1,"description":"d"}"#,
        ) {
            Ok(_) => assert!(false),
            Err(e) => assert!(
                e.to_string()
                    .contains("invalid value: integer `-1`, expected u32"),
                "{e}"
            ),
        }
        assert!(de::<ServiceItem>(r#"{"id":"s","name":"n","category":"c","platforms":"web","status":"healthy","latency_ms":1,"description":"d"}"#).is_err());
        assert_eq!(
            de::<ServiceItem>(
                r#"{"id":"svc-1","name":"Auth","category":"Security","platforms":["web","desktop"],"status":"healthy","latency_ms":12,"description":"Authentication","region":"eu"}"#
            ),
            Ok(item())
        );
    }
}
