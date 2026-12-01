use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bifrost_adapters::{
    PlatformBrowserCatalog, PlatformBrowserLauncher, PlatformContainerCatalog,
    PlatformLinkReceiver, PlatformProfileCatalog, TomlConfigStore,
};
use bifrost_core::Error;
use bifrost_core::ports::LinkReceiver;
use bifrost_core::usecase::OpenUrl;

fn main() -> Result<(), Error> {
    PlatformLinkReceiver.run(Box::new(|url| {
        for line in open(url) {
            log(&line);
        }
    }))
}

fn open(url: &str) -> Vec<String> {
    let opened = TomlConfigStore::from_env().and_then(|store| {
        OpenUrl::new(
            store,
            PlatformBrowserCatalog,
            PlatformProfileCatalog,
            PlatformContainerCatalog,
            PlatformBrowserLauncher,
        )
        .execute(url, None)
    });
    match opened {
        Ok(warnings) => warnings
            .iter()
            .map(|warning| {
                format!("warning: {warning}, opened {url} in the system browser instead")
            })
            .collect(),
        Err(error) => vec![format!("error: cannot open {url}: {error}")],
    }
}

fn log(line: &str) {
    let Some(dir) = std::env::home_dir().map(|home| home.join("Library/Logs/bifrost")) else {
        return;
    };
    let _ = append(dir, line);
}

fn append(dir: PathBuf, line: &str) -> std::io::Result<()> {
    fs::create_dir_all(&dir)?;
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs());
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join("app.log"))?;
    writeln!(file, "{seconds} {line}")
}
