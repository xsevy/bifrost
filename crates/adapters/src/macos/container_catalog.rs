use std::path::PathBuf;

use bifrost_core::Error;
use bifrost_core::domain::{Browser, Container, Profile};
use bifrost_core::ports::ContainerCatalog;

use super::app_dirs::{app_support_dir, firefox_dir, read_parsed};
use crate::profile_files::containers_json_containers;

pub struct MacosContainerCatalog;

impl ContainerCatalog for MacosContainerCatalog {
    fn list(&self, browser: &Browser, profile: &Profile) -> Result<Vec<Container>, Error> {
        let Some(path) = containers_path(&browser.id, &profile.id) else {
            return Ok(vec![]);
        };
        read_parsed(&path, containers_json_containers).map_err(|reason| Error::Unreadable {
            what: "containers",
            path: path.display().to_string(),
            reason,
        })
    }
}

fn containers_path(bundle_id: &str, profile_id: &str) -> Option<PathBuf> {
    let dir = firefox_dir(bundle_id)?;
    Some(
        app_support_dir()
            .join(dir)
            .join(profile_id)
            .join("containers.json"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_relative_and_absolute_profile_paths() {
        assert_eq!(
            containers_path("APP.ZEN-BROWSER.ZEN", "Profiles/abc.default").unwrap(),
            app_support_dir().join("zen/Profiles/abc.default/containers.json")
        );
        assert_eq!(
            containers_path("org.mozilla.firefox", "/abs/profile").unwrap(),
            PathBuf::from("/abs/profile/containers.json")
        );
    }

    #[test]
    fn has_no_containers_outside_firefox_family() {
        let chrome = Browser {
            id: "com.google.Chrome".into(),
            name: "Chrome".into(),
        };
        let profile = Profile {
            id: "Default".into(),
            name: "Default".into(),
        };

        assert!(
            MacosContainerCatalog
                .list(&chrome, &profile)
                .unwrap()
                .is_empty()
        );
    }
}
