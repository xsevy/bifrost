use bifrost_core::domain::Container;
use serde_json::Value;

use super::non_empty_str;

const DEFAULT_NAMES: &[(&str, &str)] = &[
    ("user-context-personal", "Personal"),
    ("user-context-work", "Work"),
    ("user-context-banking", "Banking"),
    ("user-context-shopping", "Shopping"),
    ("userContextPersonal.label", "Personal"),
    ("userContextWork.label", "Work"),
    ("userContextBanking.label", "Banking"),
    ("userContextShopping.label", "Shopping"),
];

pub fn containers_json_containers(json: &str) -> Result<Vec<Container>, String> {
    let state = serde_json::from_str::<Value>(json).map_err(|e| e.to_string())?;
    let identities = state
        .get("identities")
        .and_then(Value::as_array)
        .ok_or("no identities")?;
    Ok(identities.iter().filter_map(container).collect())
}

fn container(identity: &Value) -> Option<Container> {
    if !identity.get("public")?.as_bool()? {
        return None;
    }
    let id = u32::try_from(identity.get("userContextId")?.as_u64()?).ok()?;
    let name = non_empty_str(identity, "name").or_else(|| {
        let l10n_id =
            non_empty_str(identity, "l10nId").or_else(|| non_empty_str(identity, "l10nID"))?;
        Some(
            DEFAULT_NAMES
                .iter()
                .find(|(id, _)| *id == l10n_id)
                .map_or(l10n_id, |(_, name)| name),
        )
    })?;
    Some(Container {
        id,
        name: name.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expected(id: u32, name: &str) -> Container {
        Container {
            id,
            name: name.into(),
        }
    }

    #[test]
    fn reads_public_identities_only() {
        let json = r#"{"version": 5, "identities": [
            {"userContextId": 5, "public": false, "name": "userContextIdInternal.thumbnail"},
            {"userContextId": 8, "public": true, "name": "Clients", "icon": "food", "color": "yellow"},
            {"userContextId": 4294967295, "public": false, "name": "userContextIdInternal.webextStorageLocal"}
        ]}"#;

        assert_eq!(
            containers_json_containers(json).unwrap(),
            [expected(8, "Clients")]
        );
    }

    #[test]
    fn names_default_containers_by_l10n_id() {
        let json = r#"{"identities": [
            {"userContextId": 1, "public": true, "l10nId": "user-context-personal"},
            {"userContextId": 2, "public": true, "l10nId": "user-context-unknown"},
            {"userContextId": 3, "public": true, "name": "Mine", "l10nId": "user-context-work"},
            {"userContextId": 4, "public": true, "l10nID": "userContextBanking.label"}
        ]}"#;

        assert_eq!(
            containers_json_containers(json).unwrap(),
            [
                expected(1, "Personal"),
                expected(2, "user-context-unknown"),
                expected(3, "Mine"),
                expected(4, "Banking"),
            ]
        );
    }

    #[test]
    fn skips_identity_without_id_or_name() {
        let json = r#"{"identities": [
            {"public": true, "name": "no id"},
            {"userContextId": 2, "public": true},
            {"userContextId": 4294967296, "public": true, "name": "too big"}
        ]}"#;

        assert!(containers_json_containers(json).unwrap().is_empty());
    }

    #[test]
    fn fails_on_malformed_file() {
        assert!(containers_json_containers("{").is_err());
        assert!(containers_json_containers(r#"{"version": 5}"#).is_err());
    }
}
