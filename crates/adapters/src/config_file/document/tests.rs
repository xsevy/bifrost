use super::*;

const FILE: &str = r#"# bifrost config

# fallback when no rule matches
[default]
browser = "zen" # main browser

# work org
[[rule]]
pattern = "github.com/acme/*"
browser = "zen"
profile = "work"
container = 2

# everything else on github
[[rule]]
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
            system_browser: None,
        })
    );
    assert_eq!(parsed(""), Ok(Config::default()));
}

#[test]
fn parses_inline_tables() {
    assert_eq!(
        parsed(
            "default = { browser = \"zen\" }\nrule = [{ pattern = \"a/*\", browser = \"chrome\" }]"
        ),
        Ok(Config {
            default: Some(target("zen", None, None)),
            rules: vec![rule("a/*", target("chrome", None, None))],
            system_browser: None,
        })
    );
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
            "[system]\nbrowser = \"a\"\nprofile = \"b\"",
            "unknown key `profile` in system",
        ),
        ("system = 1", "`system` must be a table"),
        (
            "[[rule]]\npattern = \"a/*\"",
            "`browser` missing in rule #1",
        ),
        ("[[rule]]\nbrowser = \"a\"", "`pattern` missing in rule #1"),
        (
            "[[rule]]\npattern = \"a/*\"\nbrowser = \"a\"\ncontainer = -1",
            "`container` in rule #1 must be a container number",
        ),
        (
            "rule = 1",
            "`rule` must be an array of tables, written as [[rule]]",
        ),
        ("default = 1", "`default` must be a table"),
        (
            "rule = [1]",
            "`rule` must be an array of tables, written as [[rule]]",
        ),
        (
            "[[rule]]\npattern = \"a/*\"\nbrowser = \"a\"\n[[rule]]\npattern = \"A/*\"\nbrowser = \"b\"",
            "pattern \"A/*\" repeats in rule #2",
        ),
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

[[rule]]
pattern = "gitlab.com"
browser = "chrome"

# everything else on github
[[rule]]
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

#[test]
fn system_browser_is_added_after_default_and_removed() {
    let mut doc: DocumentMut = FILE.parse().unwrap();
    let mut config = parse(&doc).unwrap();
    config.system_browser = Some("com.apple.Safari".to_string());

    update(&mut doc, &config);

    assert_eq!(
        doc.to_string(),
        FILE.replace(
            "\n# work org",
            "\n[system]\nbrowser = \"com.apple.Safari\"\n\n# work org"
        )
    );
    assert_eq!(parse(&doc), Ok(config.clone()));

    config.system_browser = None;
    update(&mut doc, &config);
    assert_eq!(doc.to_string(), FILE);
}
