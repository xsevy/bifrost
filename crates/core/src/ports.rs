use crate::Error;
use crate::domain::{Browser, Config, Container, Profile};

pub trait BrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error>;
}

pub trait ProfileCatalog {
    fn list(&self, browser: &Browser) -> Result<Vec<Profile>, Error>;
}

pub trait ContainerCatalog {
    fn list(&self, browser: &Browser, profile: &Profile) -> Result<Vec<Container>, Error>;
}

pub trait ConfigStore {
    fn load(&self) -> Result<Config, Error>;
    fn save(&self, config: &Config) -> Result<(), Error>;
}
