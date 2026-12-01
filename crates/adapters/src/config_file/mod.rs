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
}

impl TomlConfigStore {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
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

    fn read(&self) -> Result<DocumentMut, Error> {
        let text = match fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(e) => {
                return Err(Error::Unreadable {
                    what: "config",
                    path: self.display(),
                    reason: e.to_string(),
                });
            }
        };
        text.parse()
            .map_err(|e: toml_edit::TomlError| self.invalid(e.to_string()))
    }

    fn write(&self, text: &str) -> std::io::Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut tmp = self.path.clone().into_os_string();
        tmp.push(".tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, &self.path)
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
        document::parse(&self.read()?).map_err(|reason| self.invalid(reason))
    }

    fn save(&self, config: &Config) -> Result<(), Error> {
        let mut doc = self.read()?;
        document::update(&mut doc, config);
        self.write(&doc.to_string()).map_err(|e| Error::Unwritable {
            what: "config",
            path: self.display(),
            reason: e.to_string(),
        })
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
        fs::write(&path, "rules = [").unwrap();
        let store = TomlConfigStore::new(path.clone());

        assert!(matches!(store.load(), Err(Error::InvalidConfig { .. })));
        assert!(matches!(
            store.save(&config()),
            Err(Error::InvalidConfig { .. })
        ));
        assert_eq!(fs::read_to_string(path).unwrap(), "rules = [");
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
