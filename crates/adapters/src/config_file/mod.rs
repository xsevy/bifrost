use std::cell::RefCell;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{env, fs};

use bifrost_core::Error;
use bifrost_core::domain::Config;
use bifrost_core::ports::ConfigStore;
use toml_edit::DocumentMut;

mod document;

pub struct TomlConfigStore {
    path: PathBuf,
    loaded: RefCell<Option<String>>,
}

impl TomlConfigStore {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            loaded: RefCell::new(None),
        }
    }

    pub fn from_env() -> Result<Self, Error> {
        default_path(env::var_os("XDG_CONFIG_HOME"), env::home_dir())
            .map(Self::new)
            .ok_or(Error::Unreadable {
                what: "config",
                path: "~/.config/bifrost/config.toml".to_string(),
                reason: "home directory is unknown".to_string(),
            })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn read_text(&self) -> Result<String, Error> {
        match fs::read_to_string(&self.path) {
            Ok(text) => Ok(text),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(String::new()),
            Err(e) => Err(Error::Unreadable {
                what: "config",
                path: self.display(),
                reason: e.to_string(),
            }),
        }
    }

    fn parse(&self, text: &str) -> Result<DocumentMut, Error> {
        text.parse()
            .map_err(|e: toml_edit::TomlError| self.invalid(e.to_string()))
    }

    fn write(&self, text: &str) -> std::io::Result<()> {
        let target = match fs::canonicalize(&self.path) {
            Ok(target) => target,
            Err(e) if e.kind() == ErrorKind::NotFound => self.path.clone(),
            Err(e) => return Err(e),
        };
        if let Some(dir) = target.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut tmp = target.clone().into_os_string();
        tmp.push(format!(".{}.tmp", std::process::id()));
        fs::write(&tmp, text)?;
        if let Ok(metadata) = fs::metadata(&target) {
            fs::set_permissions(&tmp, metadata.permissions())?;
        }
        fs::rename(&tmp, &target).inspect_err(|_| {
            let _ = fs::remove_file(&tmp);
        })
    }

    fn display(&self) -> String {
        self.path.display().to_string()
    }

    fn invalid(&self, reason: String) -> Error {
        Error::InvalidConfig {
            path: self.display(),
            reason: reason.trim_end().to_string(),
        }
    }
}

impl ConfigStore for TomlConfigStore {
    fn load(&self) -> Result<Config, Error> {
        let text = self.read_text()?;
        let config = document::parse(&self.parse(&text)?).map_err(|reason| self.invalid(reason))?;
        *self.loaded.borrow_mut() = Some(text);
        Ok(config)
    }

    fn save(&self, config: &Config) -> Result<(), Error> {
        let text = self.read_text()?;
        if self
            .loaded
            .borrow()
            .as_ref()
            .is_some_and(|loaded| *loaded != text)
        {
            return Err(Error::ConfigChanged(self.display()));
        }
        let mut doc = self.parse(&text)?;
        document::update(&mut doc, config);
        let text = doc.to_string();
        self.write(&text).map_err(|e| Error::Unwritable {
            what: "config",
            path: self.display(),
            reason: e.to_string(),
        })?;
        *self.loaded.borrow_mut() = Some(text);
        Ok(())
    }
}

fn default_path(xdg_config_home: Option<OsString>, home: Option<PathBuf>) -> Option<PathBuf> {
    let base = xdg_config_home
        .map(PathBuf::from)
        .filter(|dir| dir.is_absolute())
        .or_else(|| home.map(|home| home.join(".config")))?;
    Some(base.join("bifrost").join("config.toml"))
}

#[cfg(test)]
mod tests {
    use bifrost_core::domain::{Rule, Target};

    use super::*;

    fn config() -> Config {
        Config {
            default: None,
            rules: vec![Rule {
                pattern: "github.com/*".to_string(),
                target: Target {
                    browser: "zen".to_string(),
                    profile: None,
                    container: None,
                },
            }],
            system_browser: None,
        }
    }

    #[test]
    fn missing_file_is_empty_config_and_save_creates_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = TomlConfigStore::new(dir.path().join("bifrost").join("config.toml"));

        assert_eq!(store.load(), Ok(Config::default()));
        store.save(&config()).unwrap();

        assert_eq!(store.load(), Ok(config()));
        assert!(!dir.path().join("bifrost").join("config.toml.tmp").exists());
    }

    #[test]
    fn invalid_file_fails_and_is_not_overwritten() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        fs::write(&path, "rule = [").unwrap();
        let store = TomlConfigStore::new(path.clone());

        assert!(matches!(store.load(), Err(Error::InvalidConfig { .. })));
        assert!(matches!(
            store.save(&config()),
            Err(Error::InvalidConfig { .. })
        ));
        assert_eq!(fs::read_to_string(path).unwrap(), "rule = [");
    }

    #[cfg(unix)]
    #[test]
    fn save_writes_through_symlink_and_keeps_permissions() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("dotfiles.toml");
        fs::write(&real, "").unwrap();
        fs::set_permissions(&real, fs::Permissions::from_mode(0o600)).unwrap();
        let link = dir.path().join("config.toml");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        TomlConfigStore::new(link.clone()).save(&config()).unwrap();

        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(TomlConfigStore::new(real.clone()).load(), Ok(config()));
        let mode = fs::metadata(&real).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn save_refuses_when_file_changed_since_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let store = TomlConfigStore::new(path.clone());
        store.load().unwrap();
        fs::write(&path, "# edited by hand\n").unwrap();

        assert_eq!(
            store.save(&config()),
            Err(Error::ConfigChanged(path.display().to_string()))
        );
        assert_eq!(fs::read_to_string(path).unwrap(), "# edited by hand\n");
    }

    #[test]
    fn path_prefers_absolute_xdg_config_home_over_home() {
        let home = Some(PathBuf::from("/home/u"));

        assert_eq!(
            default_path(Some("/xdg".into()), home.clone()),
            Some(PathBuf::from("/xdg/bifrost/config.toml"))
        );
        assert_eq!(
            default_path(Some("relative".into()), home.clone()),
            Some(PathBuf::from("/home/u/.config/bifrost/config.toml"))
        );
        assert_eq!(
            default_path(None, home),
            Some(PathBuf::from("/home/u/.config/bifrost/config.toml"))
        );
        assert_eq!(default_path(None, None), None);
    }
}
