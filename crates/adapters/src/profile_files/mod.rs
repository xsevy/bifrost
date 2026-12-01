use serde_json::Value;

mod chromium;
mod containers;
mod extensions;
mod firefox;

pub use chromium::local_state_profiles;
pub use containers::containers_json_containers;
pub use extensions::extensions_json_active_ids;
pub use firefox::profiles_ini_profiles;

fn non_empty_str<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}
