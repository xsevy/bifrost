use crate::Error;
use crate::domain::{Browser, Config, Container, Profile, ResolvedTarget};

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

pub trait BrowserLauncher {
    fn open(&self, target: &ResolvedTarget, url: &str) -> Result<(), Error>;
    fn open_system(&self, url: &str) -> Result<(), Error>;
}

pub trait DefaultBrowserRegistry {
    fn own_id(&self) -> &str;
    fn current(&self) -> Result<Vec<String>, Error>;
    fn make_own_default(&self) -> Result<(), Error>;
}

pub type OnLink = Box<dyn FnMut(&str)>;

pub trait LinkReceiver {
    fn run(&self, on_link: OnLink) -> Result<(), Error>;
}

pub trait Notifier {
    fn notify(&self, message: &str) -> Result<(), Error>;
}
