use std::ffi::OsString;
use std::process::{Command, Stdio};

use bifrost_core::Error;
use bifrost_core::domain::{Container, ResolvedTarget};
use bifrost_core::ports::BrowserLauncher;
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};

use super::OWN_BUNDLE_ID;
use super::app_dirs::{Engine, firefox_profile_dir, read_parsed};
use super::launch_services::default_handler;
use crate::profile_files::extensions_json_active_ids;

const CONTAINER_EXTENSION_ID: &str = "{f069aec0-43c5-4bbf-b6b4-df95c4326b98}";

pub struct MacosBrowserLauncher;

impl BrowserLauncher for MacosBrowserLauncher {
    fn open(&self, target: &ResolvedTarget, url: &str) -> Result<(), Error> {
        if let Some((profile, Some(_))) = &target.profile {
            check_container_extension(target, &profile.id)?;
        }
        run_open(Some(&target.browser.name), open_args(target, url))
    }

    fn open_system(&self, url: &str) -> Result<(), Error> {
        let scheme = url.split_once(':').map_or("https", |(scheme, _)| scheme);
        if default_handler(&scheme.to_lowercase())
            .is_some_and(|id| id.eq_ignore_ascii_case(OWN_BUNDLE_ID))
        {
            return Err(Error::LaunchFailed {
                browser: None,
                reason: "bifrost is the default browser itself, name the browser to fall back to under [system] in the config".into(),
            });
        }
        run_open(None, vec![url.into()])
    }
}

fn open_args(target: &ResolvedTarget, url: &str) -> Vec<OsString> {
    let bundle_id = target.browser.id.as_str();
    let plain = || vec!["-b".into(), bundle_id.into(), url.into()];
    let Some((profile, container)) = &target.profile else {
        return plain();
    };
    let mut args: Vec<OsString> = vec!["-n".into(), "-b".into(), bundle_id.into(), "--args".into()];
    if let Some(Engine::Chromium(_)) = Engine::of(bundle_id) {
        args.push(format!("--profile-directory={}", profile.id).into());
        args.push(url.into());
    } else if let Some(dir) = firefox_profile_dir(bundle_id, &profile.id) {
        args.push("--profile".into());
        args.push(dir.into());
        args.push(match container {
            Some(container) => container_link(container, url).into(),
            None => url.into(),
        });
    } else {
        return plain();
    }
    args
}

fn check_container_extension(target: &ResolvedTarget, profile_id: &str) -> Result<(), Error> {
    let Some(dir) = firefox_profile_dir(&target.browser.id, profile_id) else {
        return Ok(());
    };
    let path = dir.join("extensions.json");
    let active =
        read_parsed(&path, extensions_json_active_ids).map_err(|reason| Error::Unreadable {
            what: "extensions",
            path: path.display().to_string(),
            reason,
        })?;
    if active.iter().any(|id| id == CONTAINER_EXTENSION_ID) {
        return Ok(());
    }
    Err(Error::LaunchFailed {
        browser: Some(target.browser.name.clone()),
        reason: "containers need the \"Open external links in a container\" extension enabled in this profile".into(),
    })
}

fn container_link(container: &Container, url: &str) -> String {
    format!(
        "ext+container:id=firefox-container-{}&url={}",
        container.id,
        utf8_percent_encode(url, NON_ALPHANUMERIC)
    )
}

fn run_open(browser: Option<&str>, args: Vec<OsString>) -> Result<(), Error> {
    let failed = |reason: String| Error::LaunchFailed {
        browser: browser.map(str::to_string),
        reason,
    };
    let output = Command::new("/usr/bin/open")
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

#[cfg(test)]
mod tests {
    use bifrost_core::domain::{Browser, Profile};

    use super::*;
    use crate::macos::app_dirs::app_support_dir;

    fn args(bundle_id: &str, profile: Option<(&str, Option<u32>)>, url: &str) -> Vec<String> {
        let target = ResolvedTarget {
            browser: Browser {
                id: bundle_id.into(),
                name: bundle_id.into(),
            },
            profile: profile.map(|(id, container)| {
                (
                    Profile {
                        id: id.into(),
                        name: id.into(),
                    },
                    container.map(|id| Container {
                        id,
                        name: "Work".into(),
                    }),
                )
            }),
        };
        open_args(&target, url)
            .into_iter()
            .map(|a| a.into_string().unwrap())
            .collect()
    }

    #[test]
    fn without_profile_lets_the_browser_pick() {
        assert_eq!(
            args("com.apple.Safari", None, "https://a.com"),
            ["-b", "com.apple.Safari", "https://a.com"]
        );
    }

    #[test]
    fn chromium_profile_goes_as_profile_directory() {
        assert_eq!(
            args(
                "com.google.Chrome",
                Some(("Profile 1", None)),
                "https://a.com"
            ),
            [
                "-n",
                "-b",
                "com.google.Chrome",
                "--args",
                "--profile-directory=Profile 1",
                "https://a.com"
            ]
        );
    }

    #[test]
    fn firefox_profile_goes_as_absolute_dir_and_container_as_extension_link() {
        let dir = app_support_dir().join("zen/Profiles/abc");

        assert_eq!(
            args(
                "app.zen-browser.zen",
                Some(("Profiles/abc", Some(2))),
                "https://a.com/?q=1&r=2"
            ),
            [
                "-n",
                "-b",
                "app.zen-browser.zen",
                "--args",
                "--profile",
                dir.to_str().unwrap(),
                "ext+container:id=firefox-container-2&url=https%3A%2F%2Fa%2Ecom%2F%3Fq%3D1%26r%3D2"
            ]
        );
    }
}
