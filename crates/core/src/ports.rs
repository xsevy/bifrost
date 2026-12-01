use crate::Error;
use crate::domain::{Browser, Container, Profile};

pub trait BrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error>;
}

pub trait ProfileCatalog {
    fn list(&self, browser: &Browser) -> Result<Vec<Profile>, Error>;
}

pub trait ContainerCatalog {
    fn list(&self, browser: &Browser, profile: &Profile) -> Result<Vec<Container>, Error>;
}
