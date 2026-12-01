use std::io::Write;

use bifrost_adapters::{
    PlatformBrowserCatalog, PlatformContainerCatalog, PlatformProfileCatalog, TomlConfigStore,
};
use bifrost_core::domain::{Resolution, Rule, Target};
use bifrost_core::usecase::{AddRule, MatchUrl, RemoveRule, SetDefault, ShowConfig};
use clap::{Args, Subcommand};

use super::{BROWSER_HELP, CONTAINER_HELP, PROFILE_HELP, field};

#[derive(Subcommand)]
pub enum ConfigCommand {
    #[command(about = "Print the config file path")]
    Path,
    #[command(about = "Print the default target and the numbered rules")]
    Show,
    #[command(about = "Set the target used when no rule matches, instead of the system browser")]
    Default {
        #[command(flatten)]
        target: Option<TargetArgs>,
        #[arg(
            long,
            conflicts_with = "browser",
            help = "Go back to the system browser"
        )]
        clear: bool,
    },
    #[command(about = "Add a rule, the first rule whose pattern matches a link wins")]
    Add {
        #[arg(
            help = "host/path glob where * matches anything, a pattern without / covers the whole host"
        )]
        pattern: String,
        #[command(flatten)]
        target: TargetArgs,
        #[arg(
            long,
            value_name = "N",
            help = "Insert before rule N instead of appending"
        )]
        at: Option<usize>,
    },
    #[command(about = "Remove the rule with this pattern")]
    Remove { pattern: String },
    #[command(about = "Show which rule or default opens a link")]
    Match { url: String },
}

#[derive(Args)]
#[group(requires = "browser")]
pub struct TargetArgs {
    #[arg(help = BROWSER_HELP)]
    browser: String,
    #[arg(long, help = PROFILE_HELP)]
    profile: Option<String>,
    #[arg(
        long,
        requires = "profile",
        help = CONTAINER_HELP
    )]
    container: Option<u32>,
}

impl From<TargetArgs> for Target {
    fn from(args: TargetArgs) -> Self {
        Target {
            browser: args.browser,
            profile: args.profile,
            container: args.container,
        }
    }
}

pub fn run(command: ConfigCommand) -> anyhow::Result<()> {
    let store = TomlConfigStore::from_env()?;
    let mut out = std::io::stdout().lock();
    match command {
        ConfigCommand::Path => writeln!(out, "{}", store.path().display())?,
        ConfigCommand::Show => {
            let config = ShowConfig::new(store).execute()?;
            if let Some(target) = &config.default {
                writeln!(out, "default\t{}", target_fields(target))?;
            }
            for (i, rule) in config.rules.iter().enumerate() {
                writeln!(out, "{}", rule_fields(i + 1, rule))?;
            }
            if let Some(browser) = &config.system_browser {
                writeln!(out, "system\t{}", field(browser))?;
            }
        }
        ConfigCommand::Default { target, clear: _ } => SetDefault::new(
            store,
            PlatformBrowserCatalog,
            PlatformProfileCatalog,
            PlatformContainerCatalog,
        )
        .execute(target.map(Target::from))?,
        ConfigCommand::Add {
            pattern,
            target,
            at,
        } => AddRule::new(
            store,
            PlatformBrowserCatalog,
            PlatformProfileCatalog,
            PlatformContainerCatalog,
        )
        .execute(
            Rule {
                pattern,
                target: target.into(),
            },
            at,
        )?,
        ConfigCommand::Remove { pattern } => {
            RemoveRule::new(store).execute(&pattern)?;
        }
        ConfigCommand::Match { url } => match MatchUrl::new(store).execute(&url)? {
            Resolution::Rule { position, rule } => {
                writeln!(out, "{}", rule_fields(position, &rule))?
            }
            Resolution::Default(target) => writeln!(out, "default\t{}", target_fields(&target))?,
            Resolution::System(Some(browser)) => writeln!(out, "system\t{}", field(&browser))?,
            Resolution::System(None) => writeln!(out, "system")?,
        },
    }
    Ok(())
}

fn rule_fields(position: usize, rule: &Rule) -> String {
    format!(
        "{position}\t{}\t{}",
        field(&rule.pattern),
        target_fields(&rule.target)
    )
}

fn target_fields(target: &Target) -> String {
    format!(
        "{}\t{}\t{}",
        field(&target.browser),
        target.profile.as_deref().map_or(String::new(), field),
        target.container.map_or(String::new(), |c| c.to_string())
    )
}
