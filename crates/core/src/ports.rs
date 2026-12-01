use crate::Error;
use crate::domain::{Browser, Profile};

pub trait BrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error>;
}

pub trait ProfileCatalog {
    fn list(&self, browser: &Browser) -> Result<Vec<Profile>, Error>;
}
