use std::io::Write;

use bifrost_adapters::{PlatformBrowserCatalog, PlatformContainerCatalog, PlatformProfileCatalog};
use bifrost_core::domain::Browser;
use bifrost_core::usecase::{ListBrowserProfiles, ListBrowsers};

pub fn run(profiles: bool, containers: bool) -> anyhow::Result<()> {
    let mut out = std::io::stdout().lock();
    if !profiles && !containers {
        for browser in ListBrowsers::new(PlatformBrowserCatalog).execute()? {
            write_browser(&mut out, &browser)?;
        }
        return Ok(());
    }
    let usecase = ListBrowserProfiles::new(
        PlatformBrowserCatalog,
        PlatformProfileCatalog,
        PlatformContainerCatalog,
    );
    for entry in usecase.execute(containers)? {
        write_browser(&mut out, &entry.browser)?;
        let browser_name = field(&entry.browser.name);
        for profile in entry.profiles {
            let (id, name) = (&profile.profile.id, &profile.profile.name);
            writeln!(out, "\t{}\t{}", field(id), field(name))?;
            for container in profile.containers {
                writeln!(out, "\t\t{}\t{}", container.id, field(&container.name))?;
            }
            if let Some(error) = profile.error {
                eprintln!("warning: {browser_name} {}: {error}", field(name));
            }
        }
        if let Some(error) = entry.error {
            eprintln!("warning: {browser_name}: {error}");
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
