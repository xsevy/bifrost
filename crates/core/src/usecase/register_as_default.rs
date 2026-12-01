use crate::Error;
use crate::ports::{BrowserCatalog, ConfigStore, DefaultBrowserRegistry};

pub struct RegisterAsDefault<S, C, R> {
    store: S,
    browsers: C,
    registry: R,
}

impl<S: ConfigStore, C: BrowserCatalog, R: DefaultBrowserRegistry> RegisterAsDefault<S, C, R> {
    pub fn new(store: S, browsers: C, registry: R) -> Self {
        Self {
            store,
            browsers,
            registry,
        }
    }

    pub fn execute(&self) -> Result<Option<String>, Error> {
        let mut config = self.store.load()?;
        if config.system_browser.is_none() {
            let browsers = self.browsers.list()?;
            let previous = self.registry.current()?.into_iter().find_map(|id| {
                if id.eq_ignore_ascii_case(self.registry.own_id()) {
                    return None;
                }
                browsers
                    .iter()
                    .find(|b| b.id.eq_ignore_ascii_case(&id))
                    .map(|b| b.id.clone())
            });
            if let Some(previous) = previous {
                config.system_browser = Some(previous);
                self.store.save(&config)?;
            }
        }
        self.registry.make_own_default()?;
        Ok(config.system_browser)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;
    use crate::usecase::fakes::{FakeBrowsers, FakeStore};

    struct FakeRegistry {
        current: RefCell<Vec<String>>,
        registered: Cell<bool>,
    }

    impl FakeRegistry {
        fn with_current(current: &[&str]) -> Self {
            Self {
                current: RefCell::new(current.iter().map(|id| id.to_string()).collect()),
                registered: Cell::new(false),
            }
        }
    }

    impl DefaultBrowserRegistry for &FakeRegistry {
        fn own_id(&self) -> &str {
            "dev.bifrost.Bifrost"
        }

        fn current(&self) -> Result<Vec<String>, Error> {
            Ok(self.current.borrow().clone())
        }

        fn make_own_default(&self) -> Result<(), Error> {
            self.registered.set(true);
            *self.current.borrow_mut() = vec![self.own_id().to_string()];
            Ok(())
        }
    }

    fn register(store: &FakeStore, registry: &FakeRegistry) -> Option<String> {
        RegisterAsDefault::new(store, FakeBrowsers, registry)
            .execute()
            .unwrap()
    }

    #[test]
    fn saves_first_known_previous_default_and_registers() {
        let store = FakeStore::default();
        let registry = FakeRegistry::with_current(&["com.jnahian.junction", "zen"]);

        assert_eq!(register(&store, &registry), Some("zen".into()));
        assert_eq!(store.0.borrow().system_browser.as_deref(), Some("zen"));
        assert!(registry.registered.get());
    }

    #[test]
    fn keeps_saved_system_browser() {
        let store = FakeStore::default();
        store.0.borrow_mut().system_browser = Some("com.apple.Safari".into());
        let registry = FakeRegistry::with_current(&["zen"]);

        assert_eq!(register(&store, &registry), Some("com.apple.Safari".into()));
        assert!(registry.registered.get());
    }

    #[test]
    fn skips_itself_unknown_apps_and_missing_default() {
        for current in [&["DEV.bifrost.bifrost"][..], &["com.jnahian.junction"], &[]] {
            let store = FakeStore::default();
            let registry = FakeRegistry::with_current(current);

            assert_eq!(register(&store, &registry), None);
            assert_eq!(store.0.borrow().system_browser, None);
            assert!(registry.registered.get());
        }
    }
}
