use bifrost_core::Error;
use bifrost_core::ports::Notifier;

use super::run;

pub struct MacosNotifier;

impl Notifier for MacosNotifier {
    fn notify(&self, message: &str) -> Result<(), Error> {
        run(
            "/usr/bin/osascript",
            [
                "-e",
                "on run argv",
                "-e",
                "display notification (item 1 of argv) with title \"Bifrost\"",
                "-e",
                "end run",
                "--",
                message,
            ],
            Error::NotifyFailed,
        )
    }
}
