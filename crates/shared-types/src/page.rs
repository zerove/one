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

#[cfg(test)]
mod boundary_tests {
    use super::*;

    fn ser<T: serde::Serialize>(v: &T) -> Result<String, String> {
        serde_json::to_string(v).map_err(|e| e.to_string())
    }
    fn de<T: serde::de::DeserializeOwned>(s: &str) -> Result<T, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }

    #[test]
    fn exact_json_and_numeric_boundaries() {
        let cases: Vec<(Page<u32>, &str)> = vec![
            (
                Page {
                    items: vec![1, 2, 3],
                    total: 10,
                    limit: 3,
                    offset: 0,
                },
                r#"{"items":[1,2,3],"total":10,"limit":3,"offset":0}"#,
            ),
            (
                Page {
                    items: vec![],
                    total: 0,
                    limit: 0,
                    offset: 0,
                },
                r#"{"items":[],"total":0,"limit":0,"offset":0}"#,
            ),
            (
                Page {
                    items: vec![1],
                    total: 1,
                    limit: crate::MAX_PAGE_LIMIT,
                    offset: 0,
                },
                r#"{"items":[1],"total":1,"limit":100,"offset":0}"#,
            ),
            (
                Page {
                    items: vec![1],
                    total: 1,
                    limit: crate::DEFAULT_PAGE_LIMIT,
                    offset: 0,
                },
                r#"{"items":[1],"total":1,"limit":50,"offset":0}"#,
            ),
            (
                Page {
                    items: vec![1],
                    total: u64::MAX,
                    limit: u32::MAX,
                    offset: u32::MAX,
                },
                r#"{"items":[1],"total":18446744073709551615,"limit":4294967295,"offset":4294967295}"#,
            ),
        ];
        for (page, text) in cases {
            assert_eq!(ser(&page), Ok(text.to_string()));
            assert_eq!(de::<Page<u32>>(text), Ok(page));
        }
        // String items, including unicode, round-trip exactly.
        let p = Page {
            items: vec!["héllo".into(), "🦀".into()],
            total: 2,
            limit: 2,
            offset: 5,
        };
        assert_eq!(
            ser(&p),
            Ok("{\"items\":[\"héllo\",\"🦀\"],\"total\":2,\"limit\":2,\"offset\":5}".to_string())
        );
        assert_eq!(
            de::<Page<String>>(
                "{\"items\":[\"héllo\",\"🦀\"],\"total\":2,\"limit\":2,\"offset\":5}"
            ),
            Ok(p)
        );
    }

    #[test]
    fn missing_type_and_overflow_errors() {
        for (json, frag) in [
            (
                r#"{"total":1,"limit":10,"offset":0}"#,
                "missing field `items`",
            ),
            (
                r#"{"items":[],"limit":10,"offset":0}"#,
                "missing field `total`",
            ),
            (
                r#"{"items":[],"total":1,"offset":0}"#,
                "missing field `limit`",
            ),
            (
                r#"{"items":[],"total":1,"limit":10}"#,
                "missing field `offset`",
            ),
        ] {
            match de::<Page<u32>>(json) {
                Ok(_) => assert!(false, "{json}"),
                Err(e) => assert!(e.to_string().contains(frag), "{e}"),
            }
        }
        match de::<Page<u32>>(r#"{"items":[],"total":-1,"limit":10,"offset":0}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(
                e.to_string()
                    .contains("invalid value: integer `-1`, expected u64"),
                "{e}"
            ),
        }
        match de::<Page<u32>>(r#"{"items":[],"total":0,"limit":-1,"offset":0}"#) {
            Ok(_) => assert!(false),
            Err(e) => assert!(
                e.to_string()
                    .contains("invalid value: integer `-1`, expected u32"),
                "{e}"
            ),
        }
        assert!(
            de::<Page<u32>>(r#"{"items":[],"total":0,"limit":4294967296,"offset":0}"#).is_err()
        );
        assert!(de::<Page<u32>>(
            r#"{"items":[],"total":18446744073709551616,"limit":10,"offset":0}"#
        )
        .is_err());
        assert!(de::<Page<u32>>(r#"{"items":[1.5],"total":1,"limit":10,"offset":0}"#).is_err());
        assert!(de::<Page<String>>(r#"{"items":[1],"total":1,"limit":10,"offset":0}"#).is_err());
        assert!(de::<Page<u32>>(r#"{"items":null,"total":0,"limit":10,"offset":0}"#).is_err());
        // Extra fields ignored (no deny_unknown_fields on Page).
        assert_eq!(
            de::<Page<u32>>(r#"{"items":[1],"total":1,"limit":10,"offset":0,"next_cursor":"c1"}"#),
            Ok(Page {
                items: vec![1],
                total: 1,
                limit: 10,
                offset: 0
            })
        );
    }
}
