use super::{Browser, Container, Profile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    pub browser: String,
    pub profile: Option<String>,
    pub container: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedTarget {
    pub browser: Browser,
    pub profile: Option<(Profile, Option<Container>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub pattern: String,
    pub target: Target,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub default: Option<Target>,
    pub rules: Vec<Rule>,
    pub system_browser: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Resolution {
    Rule { position: usize, rule: Rule },
    Default(Target),
    System(Option<String>),
}
