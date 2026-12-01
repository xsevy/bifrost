use bifrost_core::domain::{Config, Rule, Target};
use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, TableLike, value};

const TARGET_KEYS: [&str; 3] = ["browser", "profile", "container"];

pub fn parse(doc: &DocumentMut) -> Result<Config, String> {
    check_keys(
        doc.as_table(),
        &["default", "rule", "system"],
        "the top level",
    )?;
    let default = match doc.get("default") {
        None => None,
        Some(item) => {
            let table = item.as_table_like().ok_or("`default` must be a table")?;
            check_keys(table, &TARGET_KEYS, "default")?;
            Some(target(table, "default")?)
        }
    };
    let rules: Vec<Rule> = match doc.get("rule") {
        None => vec![],
        Some(item) => rule_tables(item)?
            .into_iter()
            .enumerate()
            .map(|(i, table)| rule(table, &format!("rule #{}", i + 1)))
            .collect::<Result<_, _>>()?,
    };
    for (i, rule) in rules.iter().enumerate() {
        let pattern = rule.pattern.to_lowercase();
        if rules[..i]
            .iter()
            .any(|r| r.pattern.to_lowercase() == pattern)
        {
            return Err(format!(
                "pattern {:?} repeats in rule #{}",
                rule.pattern,
                i + 1
            ));
        }
    }
    let system_browser = match doc.get("system") {
        None => None,
        Some(item) => {
            let table = item.as_table_like().ok_or("`system` must be a table")?;
            check_keys(table, &["browser"], "system")?;
            string(table, "browser", "system")?
        }
    };
    Ok(Config {
        default,
        rules,
        system_browser,
    })
}

fn rule_tables(item: &Item) -> Result<Vec<&dyn TableLike>, String> {
    const EXPECTED: &str = "`rule` must be an array of tables, written as [[rule]]";
    if let Some(tables) = item.as_array_of_tables() {
        return Ok(tables.iter().map(|t| t as &dyn TableLike).collect());
    }
    item.as_array()
        .ok_or(EXPECTED)?
        .iter()
        .map(|v| {
            v.as_inline_table()
                .map(|t| t as &dyn TableLike)
                .ok_or(EXPECTED.to_string())
        })
        .collect()
}

fn rule(table: &dyn TableLike, at: &str) -> Result<Rule, String> {
    check_keys(table, &["pattern", "browser", "profile", "container"], at)?;
    Ok(Rule {
        pattern: string(table, "pattern", at)?.ok_or(format!("`pattern` missing in {at}"))?,
        target: target(table, at)?,
    })
}

fn target(table: &dyn TableLike, at: &str) -> Result<Target, String> {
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

fn string(table: &dyn TableLike, key: &str, at: &str) -> Result<Option<String>, String> {
    table
        .get(key)
        .map(|item| {
            item.as_str()
                .map(str::to_string)
                .ok_or(format!("`{key}` in {at} must be a string"))
        })
        .transpose()
}

fn check_keys(table: &dyn TableLike, allowed: &[&str], at: &str) -> Result<(), String> {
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
    match &config.system_browser {
        Some(browser) => {
            if !doc.get("system").is_some_and(Item::is_table) {
                doc.insert("system", Item::Table(Table::new()));
            }
            if let Some(table) = doc["system"].as_table_mut() {
                set(table, "browser", Some(browser));
            }
        }
        None => {
            doc.remove("system");
        }
    }
    let mut old = match doc.remove("rule") {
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
        doc.insert("rule", Item::ArrayOfTables(rules));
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
mod tests;
