pub mod browsers;
pub mod config;

fn field(text: &str) -> String {
    text.replace(char::is_control, " ")
}
