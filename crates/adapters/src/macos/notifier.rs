use std::process::Command;

use bifrost_core::Error;
use bifrost_core::ports::Notifier;

pub struct MacosNotifier;

impl Notifier for MacosNotifier {
    fn notify(&self, message: &str) -> Result<(), Error> {
        let failed = |reason: String| Error::NotifyFailed(reason);
        let output = Command::new("/usr/bin/osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "display notification (item 1 of argv) with title \"Bifrost\"",
                "-e",
                "end run",
                "--",
                message,
            ])
            .output()
            .map_err(|e| failed(e.to_string()))?;
        if output.status.success() {
            return Ok(());
        }
        Err(failed(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ))
    }
}
