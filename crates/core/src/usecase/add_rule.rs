use crate::Error;
use crate::domain::Rule;
use crate::ports::{BrowserCatalog, ConfigStore, ContainerCatalog, ProfileCatalog};
use crate::usecase::check_target::check_target;

pub struct AddRule<S, C, P, K> {
    store: S,
    browsers: C,
    profiles: P,
    containers: K,
}

impl<S: ConfigStore, C: BrowserCatalog, P: ProfileCatalog, K: ContainerCatalog>
    AddRule<S, C, P, K>
{
    pub fn new(store: S, browsers: C, profiles: P, containers: K) -> Self {
        Self {
            store,
            browsers,
            profiles,
            containers,
        }
    }

    pub fn execute(&self, rule: Rule, position: Option<usize>) -> Result<(), Error> {
        if rule.pattern.is_empty()
            || rule.pattern.contains("://")
            || rule.pattern.contains(['?', '#'])
            || rule.pattern.contains(char::is_whitespace)
        {
            return Err(Error::InvalidPattern(rule.pattern));
        }
        let mut config = self.store.load()?;
        if config
            .rules
            .iter()
            .any(|r| r.pattern.to_lowercase() == rule.pattern.to_lowercase())
        {
            return Err(Error::DuplicateRule(rule.pattern));
        }
        let len = config.rules.len();
        let index = match position {
            None => len,
            Some(position) if (1..=len + 1).contains(&position) => position - 1,
            Some(position) => return Err(Error::PositionOutOfRange { position, len }),
        };
        check_target(
            &self.browsers,
            &self.profiles,
            &self.containers,
            &rule.target,
        )?;
        config.rules.insert(index, rule);
        self.store.save(&config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::fakes::{
        FakeBrowsers, FakeContainers, FakeProfiles, FakeStore, rule, target,
    };

    fn usecase(
        store: &FakeStore,
    ) -> AddRule<&FakeStore, FakeBrowsers, FakeProfiles, FakeContainers> {
        AddRule::new(store, FakeBrowsers, FakeProfiles, FakeContainers)
    }

    #[test]
    fn appends_or_inserts_at_one_based_position() {
        let store = FakeStore::with_rules(vec![rule("github.com/*")]);

        usecase(&store).execute(rule("gitlab.com/*"), None).unwrap();
        usecase(&store)
            .execute(rule("github.com/acme/*"), Some(1))
            .unwrap();

        assert_eq!(
            store.patterns(),
            ["github.com/acme/*", "github.com/*", "gitlab.com/*"]
        );
    }

    #[test]
    fn rejects_bad_pattern_duplicate_position_and_target() {
        let store = FakeStore::with_rules(vec![rule("github.com/*")]);
        let mut unknown = rule("x.com/*");
        unknown.target = target("edge", None, None);
        let cases = [
            (
                rule("https://x.com/*"),
                None,
                Error::InvalidPattern("https://x.com/*".to_string()),
            ),
            (
                rule("x.com/a b"),
                None,
                Error::InvalidPattern("x.com/a b".to_string()),
            ),
            (rule(""), None, Error::InvalidPattern(String::new())),
            (
                rule("x.com/watch?v=*"),
                None,
                Error::InvalidPattern("x.com/watch?v=*".to_string()),
            ),
            (
                rule("GitHub.com/*"),
                None,
                Error::DuplicateRule("GitHub.com/*".to_string()),
            ),
            (
                rule("x.com/*"),
                Some(0),
                Error::PositionOutOfRange {
                    position: 0,
                    len: 1,
                },
            ),
            (
                rule("x.com/*"),
                Some(3),
                Error::PositionOutOfRange {
                    position: 3,
                    len: 1,
                },
            ),
            (unknown, None, Error::UnknownBrowser("edge".to_string())),
        ];

        for (rule, position, error) in cases {
            assert_eq!(usecase(&store).execute(rule, position), Err(error));
        }
        assert_eq!(store.patterns(), ["github.com/*"]);
    }
}
