use super::{Browser, Container};
use crate::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ProfileEntry {
    pub profile: Profile,
    pub containers: Vec<Container>,
    pub error: Option<Error>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BrowserProfiles {
    pub browser: Browser,
    pub profiles: Vec<ProfileEntry>,
    pub error: Option<Error>,
}
