pub mod browsers;
pub mod config;
pub mod open;
pub mod register;

const BROWSER_HELP: &str = "Browser id as printed by `bifrost browsers`";
const PROFILE_HELP: &str = "Profile id as printed by `bifrost browsers --profiles`";
const CONTAINER_HELP: &str = "Container number as printed by `bifrost browsers --containers`";

fn field(text: &str) -> String {
    text.replace(char::is_control, " ")
}
