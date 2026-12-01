use crate::Error;
use crate::domain::Browser;
use crate::ports::BrowserCatalog;
use crate::usecase::sort_by_name;

pub struct ListBrowsers<C> {
    catalog: C,
}

impl<C: BrowserCatalog> ListBrowsers<C> {
    pub fn new(catalog: C) -> Self {
        Self { catalog }
    }

    pub fn execute(&self) -> Result<Vec<Browser>, Error> {
        let mut browsers = self.catalog.list()?;
        sort_by_name(&mut browsers, |b| &b.name);
        Ok(browsers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeCatalog(Vec<Browser>);

    impl BrowserCatalog for FakeCatalog {
        fn list(&self) -> Result<Vec<Browser>, Error> {
            Ok(self.0.clone())
        }
    }

    fn browser(name: &str) -> Browser {
        Browser {
            id: name.to_lowercase(),
            name: name.to_string(),
        }
    }

    #[test]
    fn returns_browsers_sorted_by_name_ignoring_case() {
        let usecase = ListBrowsers::new(FakeCatalog(vec![
            browser("Zen"),
            browser("arc"),
            browser("Firefox"),
        ]));

        let names: Vec<_> = usecase
            .execute()
            .unwrap()
            .into_iter()
            .map(|b| b.name)
            .collect();

        assert_eq!(names, ["arc", "Firefox", "Zen"]);
    }
}
