use crate::Error;
use crate::domain::{Config, Resolution};
use crate::ports::ConfigStore;

pub struct MatchUrl<S> {
    store: S,
}

impl<S: ConfigStore> MatchUrl<S> {
    pub fn new(store: S) -> Self {
        Self { store }
    }

    pub fn execute(&self, url: &str) -> Result<Resolution, Error> {
        Ok(resolve(self.store.load()?, url))
    }
}

pub(super) fn resolve(config: Config, url: &str) -> Resolution {
    let subject = url_subject(url);
    if let Some((index, rule)) = config
        .rules
        .into_iter()
        .enumerate()
        .find(|(_, rule)| pattern_matches(&rule.pattern, &subject))
    {
        return Resolution::Rule {
            position: index + 1,
            rule,
        };
    }
    match config.default {
        Some(target) => Resolution::Default(target),
        None => Resolution::System(config.system_browser),
    }
}

struct Subject {
    with_port: String,
    without_port: String,
}

fn url_subject(url: &str) -> Subject {
    let url = url.replace('\\', "/").to_lowercase();
    let rest = url.split_once("://").map_or(url.as_str(), |(_, rest)| rest);
    let rest = rest.split(['?', '#']).next().unwrap_or_default();
    let (authority, path) = rest.find('/').map_or((rest, "/"), |i| rest.split_at(i));
    let host = authority
        .rsplit_once('@')
        .map_or(authority, |(_, host)| host);
    let bare_host = match host.rsplit_once(':') {
        Some((bare, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => bare,
        _ => host,
    };
    Subject {
        with_port: format!("{host}{path}"),
        without_port: format!("{bare_host}{path}"),
    }
}

fn pattern_matches(pattern: &str, subject: &Subject) -> bool {
    let pattern = pattern.to_lowercase();
    let host = pattern.split('/').next().unwrap_or_default();
    let names_port = host
        .rsplit_once(']')
        .map_or(host, |(_, after)| after)
        .contains(':');
    let subject = if names_port {
        &subject.with_port
    } else {
        &subject.without_port
    };
    if pattern.contains('/') {
        glob_matches(&pattern, subject)
    } else {
        glob_matches(&format!("{pattern}/*"), subject)
    }
}

fn glob_matches(pattern: &str, subject: &str) -> bool {
    let mut parts = pattern.split('*');
    let first = parts.next().unwrap_or_default();
    let Some(mut rest) = subject.strip_prefix(first) else {
        return false;
    };
    let parts: Vec<&str> = parts.collect();
    let Some((last, middle)) = parts.split_last() else {
        return rest.is_empty();
    };
    for part in middle {
        match rest.find(part) {
            Some(i) => rest = &rest[i + part.len()..],
            None => return false,
        }
    }
    rest.ends_with(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usecase::fakes::{FakeStore, rule, target};

    fn position(store: &FakeStore, url: &str) -> Option<usize> {
        match MatchUrl::new(store).execute(url).unwrap() {
            Resolution::Rule { position, .. } => Some(position),
            _ => None,
        }
    }

    #[test]
    fn first_matching_rule_wins_in_file_order() {
        let store = FakeStore::with_rules(vec![rule("github.com/acme/*"), rule("github.com/*")]);

        assert_eq!(position(&store, "https://github.com/acme/repo"), Some(1));
        assert_eq!(position(&store, "https://github.com/other/repo"), Some(2));
        assert_eq!(position(&store, "https://github.com"), Some(2));
    }

    #[test]
    fn ignores_scheme_userinfo_query_fragment_and_case() {
        let store = FakeStore::with_rules(vec![rule("github.com/Acme/*")]);

        assert_eq!(
            position(&store, "HTTPS://user@GitHub.com/acme/x?tab=1#top"),
            Some(1)
        );
        assert_eq!(position(&store, "https://github.com/?q=acme/"), None);
        assert_eq!(
            position(&store, "https://evil.com\\@github.com/acme/x"),
            None
        );
    }

    #[test]
    fn pattern_without_slash_covers_whole_host() {
        let store = FakeStore::with_rules(vec![rule("*.example.com")]);

        assert_eq!(position(&store, "https://docs.example.com/a/b"), Some(1));
        assert_eq!(position(&store, "https://example.com/a"), None);
        assert_eq!(position(&store, "https://docs.example.com.evil.io/"), None);
    }

    #[test]
    fn pattern_without_port_matches_any_port_and_with_port_only_that_one() {
        let store = FakeStore::with_rules(vec![
            rule("localhost:3000"),
            rule("localhost"),
            rule("[::1]"),
        ]);

        assert_eq!(position(&store, "http://localhost:3000/app"), Some(1));
        assert_eq!(position(&store, "http://localhost:8080/app"), Some(2));
        assert_eq!(position(&store, "http://localhost/app"), Some(2));
        assert_eq!(position(&store, "http://[::1]:8080/"), Some(3));
    }

    #[test]
    fn star_spans_slashes_and_middle_parts_must_appear_in_order() {
        assert!(glob_matches("a.com/*/issues/*", "a.com/x/y/issues/1"));
        assert!(!glob_matches("a.com/*/issues/*", "a.com/x/pulls/1"));
        assert!(glob_matches("a.com/x", "a.com/x"));
        assert!(!glob_matches("a.com/x", "a.com/xy"));
        assert!(!glob_matches("a*a", "a"));
    }

    #[test]
    fn falls_back_to_default_then_system() {
        let store = FakeStore::with_rules(vec![rule("github.com/*")]);

        assert_eq!(
            MatchUrl::new(&store)
                .execute("https://example.com")
                .unwrap(),
            Resolution::System(None)
        );

        store.0.borrow_mut().system_browser = Some("zen".into());
        assert_eq!(
            MatchUrl::new(&store)
                .execute("https://example.com")
                .unwrap(),
            Resolution::System(Some("zen".into()))
        );

        store.0.borrow_mut().default = Some(target("zen", None, None));
        assert_eq!(
            MatchUrl::new(&store)
                .execute("https://example.com")
                .unwrap(),
            Resolution::Default(target("zen", None, None))
        );
    }
}
