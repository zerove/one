use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

/// 服务健康状态。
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
    fn service_status_all_variants_display_default_and_trim() {
        for (status, text) in [
            (ServiceStatus::Healthy, "healthy"),
            (ServiceStatus::Degraded, "degraded"),
            (ServiceStatus::Down, "down"),
            (ServiceStatus::Unknown, "unknown"),
        ] {
            assert_eq!(status.as_str(), text);
            assert_eq!(status.to_string(), text);
            assert_eq!(text.parse::<ServiceStatus>(), Ok(status));
            assert_eq!(
                format!("  {} ", text.to_uppercase()).parse::<ServiceStatus>(),
                Ok(status)
            );
        }
        assert_eq!(ServiceStatus::default(), ServiceStatus::Unknown);
        // Serde is strict (unlike FromStr): case / unknown variants rejected.
        assert!(serde_json::from_str::<ServiceStatus>("\"Healthy\"").is_err());
        assert!(serde_json::from_str::<ServiceStatus>("\"bogus\"").is_err());
        assert!("".parse::<ServiceStatus>().is_err());
    }
}
