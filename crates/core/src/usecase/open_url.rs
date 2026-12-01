use crate::Error;
use crate::domain::{Resolution, ResolvedTarget, Target};
use crate::ports::{
    BrowserCatalog, BrowserLauncher, ConfigStore, ContainerCatalog, ProfileCatalog,
};
use crate::usecase::check_target::check_target;
use crate::usecase::match_url::resolve;

pub struct OpenUrl<S, C, P, K, L> {
    store: S,
    browsers: C,
    profiles: P,
    containers: K,
    launcher: L,
}

impl<S: ConfigStore, C: BrowserCatalog, P: ProfileCatalog, K: ContainerCatalog, L: BrowserLauncher>
    OpenUrl<S, C, P, K, L>
{
    pub fn new(store: S, browsers: C, profiles: P, containers: K, launcher: L) -> Self {
        Self {
            store,
            browsers,
            profiles,
            containers,
            launcher,
        }
    }

    pub fn execute(&self, url: &str, target: Option<Target>) -> Result<Vec<Error>, Error> {
        if !is_web_url(url) {
            return Err(Error::InvalidUrl(url.to_string()));
        }
        if let Some(target) = target {
            let resolved = self.check(&target)?;
            return self.launcher.open(&resolved, url).map(|()| vec![]);
        }
        let config = self.store.load()?;
        let system_browser = config.system_browser.clone();
        let target = match resolve(config, url) {
            Resolution::Rule { rule, .. } => rule.target,
            Resolution::Default(target) => target,
            Resolution::System(browser) => return self.open_system(browser, url, vec![]),
        };
        match self.check(&target) {
            Ok(resolved) => self.launcher.open(&resolved, url).map(|()| vec![]),
            Err(error) => self.open_system(system_browser, url, vec![error]),
        }
    }

    fn open_system(
        &self,
        system_browser: Option<String>,
        url: &str,
        mut warnings: Vec<Error>,
    ) -> Result<Vec<Error>, Error> {
        if let Some(browser) = system_browser {
            match self.check(&Target {
                browser,
                profile: None,
                container: None,
            }) {
                Ok(resolved) => return self.launcher.open(&resolved, url).map(|()| warnings),
                Err(error) => warnings.push(error),
            }
        }
        self.launcher.open_system(url).map(|()| warnings)
    }

    fn check(&self, target: &Target) -> Result<ResolvedTarget, Error> {
        check_target(&self.browsers, &self.profiles, &self.containers, target)
    }
}

fn is_web_url(url: &str) -> bool {
    url.split_once("://").is_some_and(|(scheme, rest)| {
        !rest.is_empty()
            && (scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::fakes::{
        FakeBrowsers, FakeContainers, FakeLauncher, FakeProfiles, FakeStore, rule, target,
    };

    fn open(store: &FakeStore, url: &str, target: Option<Target>) -> Result<Vec<String>, Error> {
        let launcher = FakeLauncher::default();
        let warnings = OpenUrl::new(store, FakeBrowsers, FakeProfiles, FakeContainers, &launcher)
            .execute(url, target)?;
        let mut calls = launcher.0.take();
        calls.extend(warnings.iter().map(|e| format!("warning {e}")));
        Ok(calls)
    }

    #[test]
    fn explicit_target_wins_over_config() {
        let store = FakeStore::with_rules(vec![rule("example.com")]);

        assert_eq!(
            open(
                &store,
                "https://example.com",
                Some(target("zen", Some("work"), Some(2)))
            )
            .unwrap(),
            ["zen work 2 https://example.com"]
        );
    }

    #[test]
    fn uses_matching_rule_then_default_then_system() {
        let store = FakeStore::with_rules(vec![rule("example.com")]);

        assert_eq!(
            open(&store, "https://example.com/a", None).unwrap(),
            ["zen - - https://example.com/a"]
        );
        assert_eq!(
            open(&store, "https://other.com", None).unwrap(),
            ["system https://other.com"]
        );

        store.0.borrow_mut().default = Some(target("zen", Some("work"), None));
        assert_eq!(
            open(&store, "https://other.com", None).unwrap(),
            ["zen work - https://other.com"]
        );
    }

    #[test]
    fn accepts_only_http_and_https_links() {
        let store = FakeStore::default();

        assert_eq!(
            open(&store, "HTTPS://a.com", None).unwrap(),
            ["system HTTPS://a.com"]
        );
        for url in [
            "example.com",
            "/Applications/Calculator.app",
            "--flag",
            "file:///etc",
            "https://",
        ] {
            assert_eq!(open(&store, url, None), Err(Error::InvalidUrl(url.into())));
        }
    }

    #[test]
    fn stale_config_target_falls_back_to_system_with_warning() {
        let store = FakeStore::default();
        store.0.borrow_mut().default = Some(target("gone", None, None));

        assert_eq!(
            open(&store, "https://a.com", None).unwrap(),
            [
                "system https://a.com".to_string(),
                format!("warning {}", Error::UnknownBrowser("gone".into()))
            ]
        );
    }

    #[test]
    fn rejects_unknown_target_from_flags() {
        let store = FakeStore::default();

        assert_eq!(
            open(&store, "https://a.com", Some(target("gone", None, None))),
            Err(Error::UnknownBrowser("gone".into()))
        );
        assert_eq!(
            open(
                &store,
                "https://a.com",
                Some(target("zen", Some("work"), Some(9)))
            ),
            Err(Error::UnknownContainer {
                profile: "work".into(),
                container: 9
            })
        );
    }

    #[test]
    fn system_fallback_uses_saved_system_browser() {
        let store = FakeStore::default();
        store.0.borrow_mut().system_browser = Some("zen".into());

        assert_eq!(
            open(&store, "https://a.com", None).unwrap(),
            ["zen - - https://a.com"]
        );

        store.0.borrow_mut().default = Some(target("gone", None, None));
        assert_eq!(
            open(&store, "https://a.com", None).unwrap(),
            [
                "zen - - https://a.com".to_string(),
                format!("warning {}", Error::UnknownBrowser("gone".into()))
            ]
        );
    }

    #[test]
    fn stale_system_browser_falls_back_to_launcher_with_warning() {
        let store = FakeStore::default();
        store.0.borrow_mut().system_browser = Some("gone".into());

        assert_eq!(
            open(&store, "https://a.com", None).unwrap(),
            [
                "system https://a.com".to_string(),
                format!("warning {}", Error::UnknownBrowser("gone".into()))
            ]
        );
    }
}
