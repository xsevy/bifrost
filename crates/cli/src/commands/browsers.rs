use std::io::Write;

use bifrost_adapters::{PlatformBrowserCatalog, PlatformProfileCatalog};
use bifrost_core::domain::Browser;
use bifrost_core::usecase::{ListBrowserProfiles, ListBrowsers};

pub fn run(profiles: bool) -> anyhow::Result<()> {
    let mut out = std::io::stdout().lock();
    if !profiles {
        for browser in ListBrowsers::new(PlatformBrowserCatalog).execute()? {
            write_browser(&mut out, &browser)?;
        }
        return Ok(());
    }
    for entry in
        ListBrowserProfiles::new(PlatformBrowserCatalog, PlatformProfileCatalog).execute()?
    {
        write_browser(&mut out, &entry.browser)?;
        for profile in entry.profiles {
            writeln!(out, "\t{}\t{}", field(&profile.id), field(&profile.name))?;
        }
        if let Some(error) = entry.error {
            eprintln!("warning: {}: {error}", entry.browser.name);
        }
    }
    Ok(())
}

fn write_browser(out: &mut impl Write, browser: &Browser) -> std::io::Result<()> {
    writeln!(out, "{}\t{}", field(&browser.id), field(&browser.name))
}

fn field(text: &str) -> String {
    text.replace(char::is_control, " ")
}
