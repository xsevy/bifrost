use std::cell::RefCell;

use crate::Error;
use crate::domain::{Browser, Config, Container, Profile, ResolvedTarget, Rule, Target};
use crate::ports::{
    BrowserCatalog, BrowserLauncher, ConfigStore, ContainerCatalog, ProfileCatalog,
};

#[derive(Default)]
pub struct FakeStore(pub RefCell<Config>);

impl FakeStore {
    pub fn with_rules(rules: Vec<Rule>) -> Self {
        Self(RefCell::new(Config {
            default: None,
            rules,
            system_browser: None,
        }))
    }

    pub fn patterns(&self) -> Vec<String> {
        self.0
            .borrow()
            .rules
            .iter()
            .map(|r| r.pattern.clone())
            .collect()
    }
}

impl ConfigStore for &FakeStore {
    fn load(&self) -> Result<Config, Error> {
        Ok(self.0.borrow().clone())
    }

    fn save(&self, config: &Config) -> Result<(), Error> {
        *self.0.borrow_mut() = config.clone();
        Ok(())
    }
}

pub struct FakeBrowsers;

impl BrowserCatalog for FakeBrowsers {
    fn list(&self) -> Result<Vec<Browser>, Error> {
        Ok(vec![Browser {
            id: "zen".to_string(),
            name: "Zen".to_string(),
        }])
    }
}

pub struct FakeProfiles;

impl ProfileCatalog for FakeProfiles {
    fn list(&self, _: &Browser) -> Result<Vec<Profile>, Error> {
        Ok(vec![Profile {
            id: "work".to_string(),
            name: "Work".to_string(),
        }])
    }
}

pub struct FakeContainers;

impl ContainerCatalog for FakeContainers {
    fn list(&self, _: &Browser, _: &Profile) -> Result<Vec<Container>, Error> {
        Ok(vec![Container {
            id: 2,
            name: "Shopping".to_string(),
        }])
    }
}

pub fn target(browser: &str, profile: Option<&str>, container: Option<u32>) -> Target {
    Target {
        browser: browser.to_string(),
        profile: profile.map(str::to_string),
        container,
    }
}

pub fn rule(pattern: &str) -> Rule {
    Rule {
        pattern: pattern.to_string(),
        target: target("zen", None, None),
    }
}

#[derive(Default)]
pub struct FakeLauncher(pub RefCell<Vec<String>>);

impl BrowserLauncher for &FakeLauncher {
    fn open(&self, target: &ResolvedTarget, url: &str) -> Result<(), Error> {
        let (profile, container) = match &target.profile {
            Some((profile, container)) => (
                profile.id.clone(),
                container.as_ref().map_or("-".into(), |c| c.id.to_string()),
            ),
            None => ("-".into(), "-".into()),
        };
        self.0
            .borrow_mut()
            .push(format!("{} {profile} {container} {url}", target.browser.id));
        Ok(())
    }

    fn open_system(&self, url: &str) -> Result<(), Error> {
        self.0.borrow_mut().push(format!("system {url}"));
        Ok(())
    }
}
