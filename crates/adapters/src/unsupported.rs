use bifrost_core::Error;
use bifrost_core::domain::{Browser, Profile};
use bifrost_core::ports::{BrowserCatalog, ProfileCatalog};

pub struct UnsupportedBrowserCatalog;

impl BrowserCatalog for UnsupportedBrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error> {
        Err(Error::UnsupportedPlatform)
    }
}

pub struct UnsupportedProfileCatalog;

impl ProfileCatalog for UnsupportedProfileCatalog {
    fn list(&self, _: &Browser) -> Result<Vec<Profile>, Error> {
        Err(Error::UnsupportedPlatform)
    }
}
