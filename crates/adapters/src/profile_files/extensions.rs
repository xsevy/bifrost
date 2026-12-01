use serde_json::Value;

pub fn extensions_json_active_ids(json: &str) -> Result<Vec<String>, String> {
    let state = serde_json::from_str::<Value>(json).map_err(|e| e.to_string())?;
    let addons = state
        .get("addons")
        .and_then(Value::as_array)
        .ok_or("no addons")?;
    Ok(addons
        .iter()
        .filter(|addon| addon.get("active").and_then(Value::as_bool) == Some(true))
        .filter_map(|addon| Some(addon.get("id")?.as_str()?.to_string()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_only_active_addons() {
        let json = r#"{"addons": [
            {"id": "on@x", "active": true},
            {"id": "off@x", "active": false},
            {"id": "unknown@x"},
            {"active": true}
        ]}"#;

        assert_eq!(extensions_json_active_ids(json).unwrap(), ["on@x"]);
    }

    #[test]
    fn rejects_broken_file() {
        assert!(extensions_json_active_ids("{").is_err());
        assert_eq!(extensions_json_active_ids("{}").unwrap_err(), "no addons");
    }
}
