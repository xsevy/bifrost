use crate::Error;
use crate::domain::Browser;

pub trait BrowserCatalog {
    fn list(&self) -> Result<Vec<Browser>, Error>;
}
