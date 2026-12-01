use bifrost_core::domain::Profile;
use serde_json::Value;

pub fn local_state_profiles(local_state: &str) -> Result<Vec<Profile>, String> {
    let state = serde_json::from_str::<Value>(local_state).map_err(|e| e.to_string())?;
    let info_cache = state
        .pointer("/profile/info_cache")
        .and_then(Value::as_object)
        .ok_or("no profile.info_cache")?;
    Ok(info_cache
        .iter()
        .map(|(dir, info)| Profile {
            id: dir.clone(),
            name: info
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())
                .unwrap_or(dir)
                .to_string(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_directory_and_name_of_each_profile() {
        let state = r#"{"profile": {"info_cache": {
            "Default": {"name": "Personal"},
            "Profile 1": {"name": "Work"}
        }}}"#;

        let profiles = local_state_profiles(state).unwrap();

        assert_eq!(
            profiles,
            [
                Profile {
                    id: "Default".into(),
                    name: "Personal".into()
                },
                Profile {
                    id: "Profile 1".into(),
                    name: "Work".into()
                },
            ]
        );
    }

    #[test]
    fn falls_back_to_directory_without_name() {
        let profiles =
            local_state_profiles(r#"{"profile": {"info_cache": {"Default": {}}}}"#).unwrap();

        assert_eq!(profiles[0].name, "Default");
    }

    #[test]
    fn fails_on_malformed_state() {
        assert!(local_state_profiles("{").is_err());
        assert!(local_state_profiles(r#"{"profile": {}}"#).is_err());
    }
}
