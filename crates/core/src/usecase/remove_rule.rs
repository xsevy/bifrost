use crate::Error;
use crate::domain::Rule;
use crate::ports::ConfigStore;

pub struct RemoveRule<S> {
    store: S,
}

impl<S: ConfigStore> RemoveRule<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub fn execute(&self, pattern: &str) -> Result<Rule, Error> {
        let mut config = self.store.load()?;
        let index = config
            .rules
            .iter()
            .position(|r| r.pattern.to_lowercase() == pattern.to_lowercase())
            .ok_or_else(|| Error::RuleNotFound(pattern.to_string()))?;
        let removed = config.rules.remove(index);
        self.store.save(&config)?;
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::fakes::{FakeStore, rule};

    #[test]
    fn removes_rule_by_pattern() {
        let store = FakeStore::with_rules(vec![rule("a.com/*"), rule("b.com/*")]);

        assert_eq!(
            RemoveRule::new(&store).execute("A.com/*"),
            Ok(rule("a.com/*"))
        );
        assert_eq!(store.patterns(), ["b.com/*"]);
    }

    #[test]
    fn fails_for_missing_pattern() {
        let store = FakeStore::with_rules(vec![rule("a.com/*")]);

        assert_eq!(
            RemoveRule::new(&store).execute("c.com/*"),
            Err(Error::RuleNotFound("c.com/*".to_string()))
        );
        assert_eq!(store.patterns(), ["a.com/*"]);
    }
}
