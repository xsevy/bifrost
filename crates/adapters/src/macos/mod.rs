use std::ffi::OsStr;
use std::process::{Command, Stdio};

use bifrost_core::Error;

mod app_dirs;
mod browser_catalog;
mod container_catalog;
mod default_browser;
mod launch_services;
mod launcher;
mod link_receiver;
mod notifier;
mod profile_catalog;

pub use browser_catalog::MacosBrowserCatalog;
pub use container_catalog::MacosContainerCatalog;
pub use default_browser::MacosDefaultBrowserRegistry;
pub use launcher::MacosBrowserLauncher;
pub use link_receiver::MacosLinkReceiver;
pub use notifier::MacosNotifier;
pub use profile_catalog::MacosProfileCatalog;

const OWN_BUNDLE_ID: &str = "dev.bifrost.Bifrost";

fn run(
    program: &str,
    args: impl IntoIterator<Item = impl AsRef<OsStr>>,
    failed: impl Fn(String) -> Error,
) -> Result<(), Error> {
    let output = Command::new(program)
        .args(args)
        .stdout(Stdio::null())
        .output()
        .map_err(|e| failed(e.to_string()))?;
    if output.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
    Err(failed(if stderr.is_empty() {
        output.status.to_string()
    } else {
        stderr
    }))
}
