use bifrost_core::Error;
use bifrost_core::domain::Browser;
use bifrost_core::ports::BrowserCatalog;

pub struct MacosBrowserCatalog;

impl BrowserCatalog for MacosBrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error> {
        Err(Error::Catalog(
            "browser discovery is not implemented yet".into(),
        ))
    }
}
