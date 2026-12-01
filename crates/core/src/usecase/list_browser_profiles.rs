use crate::Error;
use crate::domain::{Browser, BrowserProfiles, Profile, ProfileEntry};
use crate::ports::{BrowserCatalog, ContainerCatalog, ProfileCatalog};
use crate::usecase::{sort_by_name, sorted_or_error};

pub struct ListBrowserProfiles<C, P, K> {
    browsers: C,
    profiles: P,
    containers: K,
}

impl<C: BrowserCatalog, P: ProfileCatalog, K: ContainerCatalog> ListBrowserProfiles<C, P, K> {
    pub fn new(browsers: C, profiles: P, containers: K) -> Self {
        Self {
            browsers,
            profiles,
            containers,
        }
    }

    pub fn execute(&self, with_containers: bool) -> Result<Vec<BrowserProfiles>, Error> {
        let mut browsers = self.browsers.list()?;
        sort_by_name(&mut browsers, |b| &b.name);
        Ok(browsers
            .into_iter()
            .map(|browser| {
                let (profiles, error) = sorted_or_error(self.profiles.list(&browser), |p| &p.name);
                let profiles = profiles
                    .into_iter()
                    .map(|profile| self.entry(&browser, profile, with_containers))
                    .collect();
                BrowserProfiles {
                    browser,
                    profiles,
                    error,
                }
            })
            .collect())
    }

    fn entry(&self, browser: &Browser, profile: Profile, with_containers: bool) -> ProfileEntry {
        let (containers, error) = if with_containers {
            sorted_or_error(self.containers.list(browser, &profile), |c| &c.name)
        } else {
            (vec![], None)
        };
        ProfileEntry {
            profile,
            containers,
            error,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::Container;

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
                "chrome" | "zen" => vec![profile("Work"), profile("home")],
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

    struct FakeContainers;

    impl ContainerCatalog for FakeContainers {
        fn list(&self, browser: &Browser, profile: &Profile) -> Result<Vec<Container>, Error> {
            match (browser.id.as_str(), profile.id.as_str()) {
                ("zen", "home") => Err(Error::UnsupportedPlatform),
                ("zen", _) => Ok(vec![container(2, "Shopping"), container(1, "banking")]),
                _ => Ok(vec![]),
            }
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

    fn container(id: u32, name: &str) -> Container {
        Container {
            id,
            name: name.to_string(),
        }
    }

    fn entry(name: &str, containers: Vec<Container>, error: Option<Error>) -> ProfileEntry {
        ProfileEntry {
            profile: profile(name),
            containers,
            error,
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
            FakeContainers,
        );

        assert_eq!(
            usecase.execute(false).unwrap(),
            [
                BrowserProfiles {
                    browser: browser("chrome", "Chrome"),
                    profiles: vec![entry("home", vec![], None), entry("Work", vec![], None)],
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
            FakeContainers,
        );

        assert_eq!(
            usecase.execute(false).unwrap(),
            [BrowserProfiles {
                browser: browser("chrome", "Chrome"),
                profiles: vec![],
                error: Some(Error::UnsupportedPlatform),
            }]
        );
    }

    #[test]
    fn lists_containers_sorted_and_keeps_profile_when_they_fail() {
        let usecase = ListBrowserProfiles::new(
            FakeBrowsers(vec![browser("zen", "Zen")]),
            FakeProfiles,
            FakeContainers,
        );

        assert_eq!(
            usecase.execute(true).unwrap()[0].profiles,
            [
                entry("home", vec![], Some(Error::UnsupportedPlatform)),
                entry(
                    "Work",
                    vec![container(1, "banking"), container(2, "Shopping")],
                    None
                ),
            ]
        );
    }
}
