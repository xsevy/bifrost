use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use bifrost_adapters::{
    PlatformBrowserCatalog, PlatformBrowserLauncher, PlatformContainerCatalog,
    PlatformLinkReceiver, PlatformNotifier, PlatformProfileCatalog, TomlConfigStore,
};
use bifrost_core::Error;
use bifrost_core::ports::{LinkReceiver, Notifier};
use bifrost_core::usecase::OpenUrl;

fn main() -> Result<(), Error> {
    PlatformLinkReceiver.run(Box::new(|url| match open(url) {
        Ok(warnings) => {
            for warning in warnings {
                log(&format!("warning: {warning} for {url}, falling back"));
            }
        }
        Err(error) => {
            let message = format!("cannot open {url}: {error}");
            log(&format!("error: {message}"));
            if let Err(error) = PlatformNotifier.notify(&message) {
                log(&format!("error: {error}"));
            }
        }
    }))
}

fn open(url: &str) -> Result<Vec<Error>, Error> {
    OpenUrl::new(
        TomlConfigStore::from_env()?,
        PlatformBrowserCatalog,
        PlatformProfileCatalog,
        PlatformContainerCatalog,
        PlatformBrowserLauncher,
    )
    .execute(url, None)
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
