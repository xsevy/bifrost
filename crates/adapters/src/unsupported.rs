use bifrost_core::Error;
use bifrost_core::domain::{Browser, Container, Profile, ResolvedTarget};
use bifrost_core::ports::{
    BrowserCatalog, BrowserLauncher, ContainerCatalog, DefaultBrowserRegistry, LinkReceiver,
    Notifier, OnLink, ProfileCatalog,
};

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

pub struct UnsupportedDefaultBrowserRegistry;

impl DefaultBrowserRegistry for UnsupportedDefaultBrowserRegistry {
    fn own_id(&self) -> &str {
        ""
    }

    fn current(&self) -> Result<Vec<String>, Error> {
        Err(Error::UnsupportedPlatform)
    }

    fn make_own_default(&self) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
}

pub struct UnsupportedLinkReceiver;

impl LinkReceiver for UnsupportedLinkReceiver {
    fn run(&self, _: OnLink) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
}

pub struct UnsupportedNotifier;

impl Notifier for UnsupportedNotifier {
    fn notify(&self, _: &str) -> Result<(), Error> {
        Err(Error::UnsupportedPlatform)
    }
}
