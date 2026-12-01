use super::Browser;
use crate::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BrowserProfiles {
    pub browser: Browser,
    pub profiles: Vec<Profile>,
    pub error: Option<Error>,
}
