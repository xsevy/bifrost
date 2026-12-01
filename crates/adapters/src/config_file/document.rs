use bifrost_core::domain::{Config, Rule, Target};
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};

const TARGET_KEYS: [&str; 3] = ["browser", "profile", "container"];

pub fn parse(doc: &DocumentMut) -> Result<Config, String> {
    check_keys(doc.as_table(), &["default", "rules"], "the top level")?;
    let default = match doc.get("default") {
        None => None,
        Some(item) => {
            let table = item.as_table().ok_or("`default` must be a table")?;
            check_keys(table, &TARGET_KEYS, "default")?;
            Some(target(table, "default")?)
        }
    };
    let rules = match doc.get("rules") {
        None => vec![],
        Some(item) => item
            .as_array_of_tables()
            .ok_or("`rules` must be an array of tables, written as [[rules]]")?
            .iter()
            .enumerate()
            .map(|(i, table)| rule(table, &format!("rules #{}", i + 1)))
            .collect::<Result<_, _>>()?,
    };
    Ok(Config { default, rules })
}

fn rule(table: &Table, at: &str) -> Result<Rule, String> {
    check_keys(table, &["pattern", "browser", "profile", "container"], at)?;
    Ok(Rule {
        pattern: string(table, "pattern", at)?.ok_or(format!("`pattern` missing in {at}"))?,
        target: target(table, at)?,
    })
}

fn target(table: &Table, at: &str) -> Result<Target, String> {
    let container = match table.get("container") {
        None => None,
        Some(item) => Some(
            item.as_integer()
                .and_then(|n| u32::try_from(n).ok())
                .ok_or(format!("`container` in {at} must be a container number"))?,
        ),
    };
    Ok(Target {
        browser: string(table, "browser", at)?.ok_or(format!("`browser` missing in {at}"))?,
        profile: string(table, "profile", at)?,
        container,
    })
}

fn string(table: &Table, key: &str, at: &str) -> Result<Option<String>, String> {
    table
        .get(key)
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or(format!("`{key}` in {at} must be a string"))
        })
        .transpose()
}

fn check_keys(table: &Table, allowed: &[&str], at: &str) -> Result<(), String> {
    match table.iter().find(|(key, _)| !allowed.contains(key)) {
        Some((key, _)) => Err(format!("unknown key `{key}` in {at}")),
        None => Ok(()),
    }
}

pub fn update(doc: &mut DocumentMut, config: &Config) {
    match &config.default {
        Some(target) => {
            if !doc.get("default").is_some_and(Item::is_table) {
                doc.insert("default", Item::Table(Table::new()));
            }
            if let Some(table) = doc["default"].as_table_mut() {
                set_target(table, target);
            }
        }
        None => {
            doc.remove("default");
        }
    }
    let mut old = match doc.remove("rules") {
        Some(Item::ArrayOfTables(old)) => old.into_iter().collect(),
        _ => vec![],
    };
    let anchor = old.iter().filter_map(Table::position).min();
    let mut rules = ArrayOfTables::new();
    for rule in &config.rules {
        let mut table = old
            .iter()
            .position(|t| t.get("pattern").and_then(Item::as_str) == Some(&rule.pattern))
            .map_or_else(Table::new, |i| old.remove(i));
        table.set_position(anchor);
        set(&mut table, "pattern", Some(rule.pattern.as_str()));
        set_target(&mut table, &rule.target);
        rules.push(table);
    }
    if !rules.is_empty() {
        doc.insert("rules", Item::ArrayOfTables(rules));
    }
}

fn set_target(table: &mut Table, target: &Target) {
    set(table, "browser", Some(target.browser.as_str()));
    set(table, "profile", target.profile.as_deref());
    match target.container {
        Some(container)
            if table.get("container").and_then(Item::as_integer) != Some(i64::from(container)) =>
        {
            table.insert("container", value(i64::from(container)));
        }
        Some(_) => {}
        None => {
            table.remove("container");
        }
    }
}

fn set(table: &mut Table, key: &str, text: Option<&str>) {
    match text {
        Some(text) if table.get(key).and_then(Item::as_str) != Some(text) => {
            table.insert(key, value(text));
        }
        Some(_) => {}
        None => {
            table.remove(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"# bifrost config

# fallback when no rule matches
[default]
browser = "zen" # main browser

# work org
[[rules]]
pattern = "github.com/acme/*"
browser = "zen"
profile = "work"
container = 2

# everything else on github
[[rules]]
pattern = "github.com/*"
browser = "chrome"
"#;

    fn target(browser: &str, profile: Option<&str>, container: Option<u32>) -> Target {
        Target {
            browser: browser.to_string(),
            profile: profile.map(str::to_string),
            container,
        }
    }

    fn rule(pattern: &str, target: Target) -> Rule {
        Rule {
            pattern: pattern.to_string(),
            target,
        }
    }

    fn parsed(text: &str) -> Result<Config, String> {
        parse(&text.parse().unwrap())
    }

    #[test]
    fn parses_default_and_rules_in_order() {
        assert_eq!(
            parsed(FILE),
            Ok(Config {
                default: Some(target("zen", None, None)),
                rules: vec![
                    rule("github.com/acme/*", target("zen", Some("work"), Some(2))),
                    rule("github.com/*", target("chrome", None, None)),
                ],
            })
        );
        assert_eq!(parsed(""), Ok(Config::default()));
    }

    #[test]
    fn rejects_unknown_keys_missing_fields_and_wrong_types() {
        let cases = [
            ("colour = 1", "unknown key `colour` in the top level"),
            (
                "[default]\nbrowser = \"a\"\nprofil = \"b\"",
                "unknown key `profil` in default",
            ),
            (
                "[[rules]]\npattern = \"a/*\"",
                "`browser` missing in rules #1",
            ),
            (
                "[[rules]]\nbrowser = \"a\"",
                "`pattern` missing in rules #1",
            ),
            (
                "[[rules]]\npattern = \"a/*\"\nbrowser = \"a\"\ncontainer = -1",
                "`container` in rules #1 must be a container number",
            ),
            (
                "rules = 1",
                "`rules` must be an array of tables, written as [[rules]]",
            ),
            ("default = 1", "`default` must be a table"),
        ];

        for (text, error) in cases {
            assert_eq!(parsed(text), Err(error.to_string()), "{text}");
        }
    }

    #[test]
    fn update_keeps_comments_of_untouched_values_and_rules() {
        let mut doc: DocumentMut = FILE.parse().unwrap();
        let mut config = parse(&doc).unwrap();
        config.default.as_mut().unwrap().profile = Some("home".to_string());
        config.rules.remove(0);
        config
            .rules
            .insert(0, rule("gitlab.com", target("chrome", None, None)));

        update(&mut doc, &config);

        assert_eq!(
            doc.to_string(),
            r#"# bifrost config

# fallback when no rule matches
[default]
browser = "zen" # main browser
profile = "home"

[[rules]]
pattern = "gitlab.com"
browser = "chrome"

# everything else on github
[[rules]]
pattern = "github.com/*"
browser = "chrome"
"#
        );
        assert_eq!(parse(&doc), Ok(config));
    }

    #[test]
    fn update_reorders_rules_and_drops_empty_sections() {
        let mut doc: DocumentMut = FILE.parse().unwrap();
        let mut config = parse(&doc).unwrap();
        config.rules.reverse();

        update(&mut doc, &config);
        assert_eq!(parse(&doc), Ok(config));

        update(&mut doc, &Config::default());
        assert_eq!(parse(&doc), Ok(Config::default()));
    }
}
