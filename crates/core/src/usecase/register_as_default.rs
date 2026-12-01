use crate::Error;
use crate::ports::{ConfigStore, DefaultBrowserRegistry};

pub struct RegisterAsDefault<S, R> {
    store: S,
    registry: R,
}

impl<S: ConfigStore, R: DefaultBrowserRegistry> RegisterAsDefault<S, R> {
    pub fn new(store: S, registry: R) -> Self {
        Self { store, registry }
    }

    pub fn execute(&self) -> Result<Option<String>, Error> {
        let mut config = self.store.load()?;
        if config.system_browser.is_none()
            && let Some(current) = self.registry.current()?
            && !current.eq_ignore_ascii_case(self.registry.own_id())
        {
            config.system_browser = Some(current);
            self.store.save(&config)?;
        }
        self.registry.make_own_default()?;
        Ok(config.system_browser)
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;
    use crate::usecase::fakes::FakeStore;

    struct FakeRegistry {
        current: RefCell<Option<String>>,
        registered: Cell<bool>,
    }

    impl FakeRegistry {
        fn with_current(current: Option<&str>) -> Self {
            Self {
                current: RefCell::new(current.map(str::to_string)),
                registered: Cell::new(false),
            }
        }
    }

    impl DefaultBrowserRegistry for &FakeRegistry {
        fn own_id(&self) -> &str {
            "dev.bifrost.Bifrost"
        }

        fn current(&self) -> Result<Option<String>, Error> {
            Ok(self.current.borrow().clone())
        }

        fn make_own_default(&self) -> Result<(), Error> {
            self.registered.set(true);
            *self.current.borrow_mut() = Some(self.own_id().to_string());
            Ok(())
        }
    }

    fn register(store: &FakeStore, registry: &FakeRegistry) -> Option<String> {
        RegisterAsDefault::new(store, registry).execute().unwrap()
    }

    #[test]
    fn saves_previous_default_and_registers() {
        let store = FakeStore::default();
        let registry = FakeRegistry::with_current(Some("app.zen-browser.zen"));

        assert_eq!(
            register(&store, &registry),
            Some("app.zen-browser.zen".into())
        );
        assert_eq!(
            store.0.borrow().system_browser.as_deref(),
            Some("app.zen-browser.zen")
        );
        assert!(registry.registered.get());
    }

    #[test]
    fn keeps_saved_system_browser() {
        let store = FakeStore::default();
        store.0.borrow_mut().system_browser = Some("com.apple.Safari".into());
        let registry = FakeRegistry::with_current(Some("app.zen-browser.zen"));

        assert_eq!(register(&store, &registry), Some("com.apple.Safari".into()));
        assert!(registry.registered.get());
    }

    #[test]
    fn skips_itself_and_missing_default() {
        for current in [Some("DEV.bifrost.bifrost"), None] {
            let store = FakeStore::default();
            let registry = FakeRegistry::with_current(current);

            assert_eq!(register(&store, &registry), None);
            assert_eq!(store.0.borrow().system_browser, None);
            assert!(registry.registered.get());
        }
    }
}
