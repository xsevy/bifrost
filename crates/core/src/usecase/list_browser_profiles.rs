use crate::Error;
use crate::domain::BrowserProfiles;
use crate::ports::{BrowserCatalog, ProfileCatalog};
use crate::usecase::sort_by_name;

pub struct ListBrowserProfiles<C, P> {
    browsers: C,
    profiles: P,
}

impl<C: BrowserCatalog, P: ProfileCatalog> ListBrowserProfiles<C, P> {
    pub fn new(browsers: C, profiles: P) -> Self {
        Self { browsers, profiles }
    }

    pub fn execute(&self) -> Result<Vec<BrowserProfiles>, Error> {
        let mut browsers = self.browsers.list()?;
        sort_by_name(&mut browsers, |b| &b.name);
        browsers
            .into_iter()
            .map(|browser| {
                let (mut profiles, error) = match self.profiles.list(&browser) {
                    Ok(profiles) => (profiles, None),
                    Err(error) => (vec![], Some(error)),
                };
                sort_by_name(&mut profiles, |p| &p.name);
                Ok(BrowserProfiles {
                    browser,
                    profiles,
                    error,
                })
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Browser, Profile};

    struct FakeBrowsers(Vec<Browser>);

    impl BrowserCatalog for FakeBrowsers {
        fn list(&self) -> Result<Vec<Browser>, Error> {
            Ok(self.0.clone())
        }
    }

    struct FakeProfiles;

    impl ProfileCatalog for FakeProfiles {
        fn list(&self, browser: &Browser) -> Result<Vec<Profile>, Error> {
            Ok(match browser.id.as_str() {
                "chrome" => vec![profile("Work"), profile("home")],
                _ => vec![],
            })
        }
    }

    struct FailingProfiles;

    impl ProfileCatalog for FailingProfiles {
        fn list(&self, _: &Browser) -> Result<Vec<Profile>, Error> {
            Err(Error::UnsupportedPlatform)
        }
    }

    fn browser(id: &str, name: &str) -> Browser {
        Browser {
            id: id.to_string(),
            name: name.to_string(),
        }
    }

    fn profile(name: &str) -> Profile {
        Profile {
            id: name.to_lowercase(),
            name: name.to_string(),
        }
    }

    #[test]
    fn returns_browsers_sorted_with_profiles_sorted_by_name_ignoring_case() {
        let usecase = ListBrowserProfiles::new(
            FakeBrowsers(vec![
                browser("safari", "Safari"),
                browser("chrome", "Chrome"),
            ]),
            FakeProfiles,
        );

        assert_eq!(
            usecase.execute().unwrap(),
            [
                BrowserProfiles {
                    browser: browser("chrome", "Chrome"),
                    profiles: vec![profile("home"), profile("Work")],
                    error: None,
                },
                BrowserProfiles {
                    browser: browser("safari", "Safari"),
                    profiles: vec![],
                    error: None,
                },
            ]
        );
    }

    #[test]
    fn keeps_browser_without_profiles_when_catalog_fails() {
        let usecase = ListBrowserProfiles::new(
            FakeBrowsers(vec![browser("chrome", "Chrome")]),
            FailingProfiles,
        );

        assert_eq!(
            usecase.execute().unwrap(),
            [BrowserProfiles {
                browser: browser("chrome", "Chrome"),
                profiles: vec![],
                error: Some(Error::UnsupportedPlatform),
            }]
        );
    }
}
