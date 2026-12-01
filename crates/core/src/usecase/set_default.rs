use crate::Error;
use crate::domain::Target;
use crate::ports::{BrowserCatalog, ConfigStore, ContainerCatalog, ProfileCatalog};
use crate::usecase::check_target::check_target;

pub struct SetDefault<S, C, P, K> {
    store: S,
    browsers: C,
    profiles: P,
    containers: K,
}

impl<S: ConfigStore, C: BrowserCatalog, P: ProfileCatalog, K: ContainerCatalog>
    SetDefault<S, C, P, K>
{
    pub fn new(store: S, browsers: C, profiles: P, containers: K) -> Self {
        Self {
            store,
            browsers,
            profiles,
            containers,
        }
    }

    pub fn execute(&self, target: Option<Target>) -> Result<(), Error> {
        if let Some(target) = &target {
            check_target(&self.browsers, &self.profiles, &self.containers, target)?;
        }
        let mut config = self.store.load()?;
        config.default = target;
        self.store.save(&config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::fakes::{FakeBrowsers, FakeContainers, FakeProfiles, FakeStore, target};

    fn usecase(
        store: &FakeStore,
    ) -> SetDefault<&FakeStore, FakeBrowsers, FakeProfiles, FakeContainers> {
        SetDefault::new(store, FakeBrowsers, FakeProfiles, FakeContainers)
    }

    #[test]
    fn sets_and_clears_default() {
        let store = FakeStore::default();
        let work = target("zen", Some("work"), Some(2));

        usecase(&store).execute(Some(work.clone())).unwrap();
        assert_eq!(store.0.borrow().default, Some(work));

        usecase(&store).execute(None).unwrap();
        assert_eq!(store.0.borrow().default, None);
    }

    #[test]
    fn rejects_unknown_browser_profile_and_container() {
        let store = FakeStore::default();
        let cases = [
            (
                target("edge", None, None),
                Error::UnknownBrowser("edge".to_string()),
            ),
            (
                target("zen", Some("home"), None),
                Error::UnknownProfile {
                    browser: "zen".to_string(),
                    profile: "home".to_string(),
                },
            ),
            (
                target("zen", Some("work"), Some(9)),
                Error::UnknownContainer {
                    profile: "work".to_string(),
                    container: 9,
                },
            ),
            (target("zen", None, Some(2)), Error::ContainerWithoutProfile),
        ];

        for (target, error) in cases {
            assert_eq!(usecase(&store).execute(Some(target)), Err(error));
        }
        assert_eq!(store.0.borrow().default, None);
    }
}
