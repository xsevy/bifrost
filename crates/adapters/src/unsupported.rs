use bifrost_core::Error;
use bifrost_core::domain::Browser;
use bifrost_core::ports::BrowserCatalog;

pub struct UnsupportedBrowserCatalog;

impl BrowserCatalog for UnsupportedBrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error> {
        Err(Error::UnsupportedPlatform)
    }
}
