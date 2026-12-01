use bifrost_core::Error;
use bifrost_core::domain::{Browser, Container, Profile, ResolvedTarget};
use bifrost_core::ports::{BrowserCatalog, BrowserLauncher, ContainerCatalog, ProfileCatalog};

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

pub struct UnsupportedContainerCatalog;

impl ContainerCatalog for UnsupportedContainerCatalog {
    fn list(&self, _: &Browser, _: &Profile) -> Result<Vec<Container>, Error> {
        Err(Error::UnsupportedPlatform)
    }
}

pub struct UnsupportedBrowserLauncher;

impl BrowserLauncher for UnsupportedBrowserLauncher {
    fn open(&self, _: &ResolvedTarget, _: &str) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }

    fn open_system(&self, _: &str) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
}
