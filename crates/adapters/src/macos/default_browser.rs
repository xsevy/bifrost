use bifrost_core::Error;
use bifrost_core::ports::DefaultBrowserRegistry;

use super::OWN_BUNDLE_ID;
use super::launch_services::{default_handler, set_default_handler};

const SCHEMES: [&str; 2] = ["https", "http"];
const APPLICATION_NOT_FOUND: i32 = -10814;

pub struct MacosDefaultBrowserRegistry;

impl DefaultBrowserRegistry for MacosDefaultBrowserRegistry {
    fn own_id(&self) -> &str {
        OWN_BUNDLE_ID
    }

    fn current(&self) -> Result<Vec<String>, Error> {
        let mut handlers: Vec<String> = SCHEMES.into_iter().filter_map(default_handler).collect();
        handlers.dedup();
        Ok(handlers)
    }

    fn make_own_default(&self) -> Result<(), Error> {
        for scheme in SCHEMES {
            set_default_handler(scheme, OWN_BUNDLE_ID).map_err(|status| Error::RegisterFailed {
                reason: match status {
                    APPLICATION_NOT_FOUND => {
                        "Bifrost.app is not installed, build it with scripts/bundle_app.sh".into()
                    }
                    status => format!("LaunchServices error {status} for {scheme}"),
                },
            })?;
        }
        Ok(())
    }
}
