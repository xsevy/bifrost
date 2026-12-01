use bifrost_adapters::macos::MacosBrowserCatalog;
use bifrost_core::usecase::ListBrowsers;

pub fn run() -> anyhow::Result<()> {
    for browser in ListBrowsers::new(MacosBrowserCatalog).execute()? {
        println!("{}\t{}", browser.id, browser.name);
    }
    Ok(())
}
