use std::io::ErrorKind;
use std::path::PathBuf;

use bifrost_core::Error;
use bifrost_core::domain::{Browser, Profile};
use bifrost_core::ports::ProfileCatalog;

use crate::profile_files::{local_state_profiles, profiles_ini_profiles};

type Parser = fn(&str) -> Result<Vec<Profile>, String>;

const CHROMIUM_DIRS: &[(&str, &str)] = &[
    ("com.google.Chrome", "Google/Chrome"),
    ("com.google.Chrome.beta", "Google/Chrome Beta"),
    ("com.google.Chrome.dev", "Google/Chrome Dev"),
    ("com.google.Chrome.canary", "Google/Chrome Canary"),
    ("com.google.chrome.for.testing", "Google/Chrome for Testing"),
    ("org.chromium.Chromium", "Chromium"),
    ("com.brave.Browser", "BraveSoftware/Brave-Browser"),
    ("com.brave.Browser.beta", "BraveSoftware/Brave-Browser-Beta"),
    (
        "com.brave.Browser.nightly",
        "BraveSoftware/Brave-Browser-Nightly",
    ),
    ("com.microsoft.edgemac", "Microsoft Edge"),
    ("com.microsoft.edgemac.Beta", "Microsoft Edge Beta"),
    ("com.microsoft.edgemac.Dev", "Microsoft Edge Dev"),
    ("com.microsoft.edgemac.Canary", "Microsoft Edge Canary"),
    ("com.vivaldi.Vivaldi", "Vivaldi"),
    ("company.thebrowser.Browser", "Arc/User Data"),
    ("net.imput.helium", "net.imput.helium"),
];

const FIREFOX_DIRS: &[(&str, &str)] = &[
    ("org.mozilla.firefox", "Firefox"),
    ("org.mozilla.firefoxdeveloperedition", "Firefox"),
    ("org.mozilla.nightly", "Firefox"),
    ("org.mozilla.librewolf", "librewolf"),
    ("net.waterfox.waterfox", "Waterfox"),
    ("app.zen-browser.zen", "zen"),
];

pub struct MacosProfileCatalog;

impl ProfileCatalog for MacosProfileCatalog {
    fn list(&self, browser: &Browser) -> Result<Vec<Profile>, Error> {
        let Some((dir, file, parse)) = profile_source(&browser.id) else {
            return Ok(vec![]);
        };
        let path = std::env::home_dir()
            .unwrap_or_default()
            .join("Library/Application Support")
            .join(dir)
            .join(file);
        let unreadable = |reason: String| Error::UnreadableProfiles {
            path: path.display().to_string(),
            reason,
        };
        match std::fs::read_to_string(&path) {
            Ok(text) => parse(&text).map_err(unreadable),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(vec![]),
            Err(e) => Err(unreadable(e.to_string())),
        }
    }
}

fn profile_source(bundle_id: &str) -> Option<(PathBuf, &'static str, Parser)> {
    let find = |dirs: &[(&str, &'static str)]| {
        dirs.iter()
            .find(|(id, _)| id.eq_ignore_ascii_case(bundle_id))
            .map(|(_, dir)| PathBuf::from(dir))
    };
    find(CHROMIUM_DIRS)
        .map(|dir| (dir, "Local State", local_state_profiles as Parser))
        .or_else(|| {
            find(FIREFOX_DIRS).map(|dir| (dir, "profiles.ini", profiles_ini_profiles as Parser))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_source_by_bundle_id_ignoring_case() {
        let (dir, file, _) = profile_source("COM.GOOGLE.CHROME").unwrap();
        assert_eq!((dir, file), (PathBuf::from("Google/Chrome"), "Local State"));

        let (dir, file, _) = profile_source("app.zen-browser.zen").unwrap();
        assert_eq!((dir, file), (PathBuf::from("zen"), "profiles.ini"));
    }

    #[test]
    fn has_no_profiles_for_unknown_browser() {
        let safari = Browser {
            id: "com.apple.Safari".into(),
            name: "Safari".into(),
        };

        assert!(MacosProfileCatalog.list(&safari).unwrap().is_empty());
    }
}
