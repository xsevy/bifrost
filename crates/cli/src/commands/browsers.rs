use std::io::Write;

use bifrost_adapters::PlatformBrowserCatalog;
use bifrost_core::usecase::ListBrowsers;

pub fn run() -> anyhow::Result<()> {
    let mut out = std::io::stdout().lock();
    for browser in ListBrowsers::new(PlatformBrowserCatalog).execute()? {
        writeln!(out, "{}\t{}", browser.id, browser.name)?;
    }
    Ok(())
}
