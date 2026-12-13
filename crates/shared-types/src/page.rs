use serde::{Deserialize, Serialize};

/// 分页集合，供列表接口返回。
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub total: u64,
    pub limit: u32,
    pub offset: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn page_empty_and_zero_offset_boundaries_round_trip() {
        let empty = Page::<String> {
            items: Vec::new(),
            total: 0,
            limit: crate::DEFAULT_PAGE_LIMIT,
            offset: 0,
        };
        let json = serde_json::to_string(&empty).unwrap();
        assert_eq!(json, r#"{"items":[],"total":0,"limit":50,"offset":0}"#);
        assert_eq!(serde_json::from_str::<Page<String>>(&json).unwrap(), empty);
        // Missing fields are errors, not defaults.
        assert!(
            serde_json::from_str::<Page<u32>>(r#"{"items":[1],"total":1,"limit":10}"#).is_err()
        );
    }
}
