use std::path::PathBuf;

use bifrost_core::Error;
use bifrost_core::domain::{Browser, Profile};
use bifrost_core::ports::ProfileCatalog;

use super::app_dirs::{app_support_dir, chromium_dir, firefox_dir, read_parsed};
use crate::profile_files::{local_state_profiles, profiles_ini_profiles};

type Parser = fn(&str) -> Result<Vec<Profile>, String>;

pub struct MacosProfileCatalog;

impl ProfileCatalog for MacosProfileCatalog {
    fn list(&self, browser: &Browser) -> Result<Vec<Profile>, Error> {
        let Some((dir, file, parse)) = profile_source(&browser.id) else {
            return Ok(vec![]);
        };
        let path = app_support_dir().join(dir).join(file);
        read_parsed(&path, parse).map_err(|reason| Error::Unreadable {
            what: "profiles",
            path: path.display().to_string(),
            reason,
        })
    }
}

fn profile_source(bundle_id: &str) -> Option<(PathBuf, &'static str, Parser)> {
    chromium_dir(bundle_id)
        .map(|dir| (dir, "Local State", local_state_profiles as Parser))
        .or_else(|| {
            firefox_dir(bundle_id).map(|dir| (dir, "profiles.ini", profiles_ini_profiles as Parser))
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
