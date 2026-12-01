use crate::Error;
use crate::domain::Config;
use crate::ports::ConfigStore;

pub struct ShowConfig<S> {
    store: S,
}

impl<S: ConfigStore> ShowConfig<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub fn execute(&self) -> Result<Config, Error> {
        self.store.load()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::fakes::{FakeStore, rule};

    #[test]
    fn returns_stored_config() {
        let store = FakeStore::with_rules(vec![rule("github.com/*")]);

        assert_eq!(
            ShowConfig::new(&store).execute().unwrap().rules,
            [rule("github.com/*")]
        );
    }
}
