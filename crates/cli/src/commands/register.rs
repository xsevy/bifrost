use bifrost_adapters::{PlatformBrowserCatalog, PlatformDefaultBrowserRegistry, TomlConfigStore};
use bifrost_core::usecase::RegisterAsDefault;

pub fn run() -> anyhow::Result<()> {
    let system_browser = RegisterAsDefault::new(
        TomlConfigStore::from_env()?,
        PlatformBrowserCatalog,
        PlatformDefaultBrowserRegistry,
    )
    .execute()?;
    match system_browser {
        Some(browser) => println!("links no rule matches open in {browser}"),
        None => {
            eprintln!("warning: no browser to fall back to, name one under [system] in the config")
        }
    }
    Ok(())
}
