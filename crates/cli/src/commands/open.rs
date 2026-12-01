use bifrost_adapters::{
    PlatformBrowserCatalog, PlatformBrowserLauncher, PlatformContainerCatalog,
    PlatformProfileCatalog, TomlConfigStore,
};
use bifrost_core::domain::Target;
use bifrost_core::usecase::OpenUrl;
use clap::Args;

use super::{BROWSER_HELP, CONTAINER_HELP, PROFILE_HELP};

#[derive(Args)]
pub struct OpenArgs {
    url: String,
    #[arg(
        long,
        help = format!("{BROWSER_HELP}, instead of the one the config picks")
    )]
    browser: Option<String>,
    #[arg(
        long,
        requires = "browser",
        help = PROFILE_HELP
    )]
    profile: Option<String>,
    #[arg(
        long,
        requires = "profile",
        help = CONTAINER_HELP
    )]
    container: Option<u32>,
}

pub fn run(args: OpenArgs) -> anyhow::Result<()> {
    let target = args.browser.map(|browser| Target {
        browser,
        profile: args.profile,
        container: args.container,
    });
    let warning = OpenUrl::new(
        TomlConfigStore::from_env()?,
        PlatformBrowserCatalog,
        PlatformProfileCatalog,
        PlatformContainerCatalog,
        PlatformBrowserLauncher,
    )
    .execute(&args.url, target)?;
    if let Some(warning) = warning {
        eprintln!("warning: {warning}, opened in the system default browser");
    }
    Ok(())
}
