use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnsupportedPlatform,
    Unreadable {
        what: &'static str,
        path: String,
        reason: String,
    },
    Unwritable {
        what: &'static str,
        path: String,
        reason: String,
    },
    InvalidConfig {
        path: String,
        reason: String,
    },
    ConfigChanged(String),
    InvalidPattern(String),
    DuplicateRule(String),
    RuleNotFound(String),
    PositionOutOfRange {
        position: usize,
        len: usize,
    },
    UnknownBrowser(String),
    UnknownProfile {
        browser: String,
        profile: String,
    },
    UnknownContainer {
        profile: String,
        container: u32,
    },
    ContainerWithoutProfile,
    InvalidUrl(String),
    LaunchFailed {
        browser: Option<String>,
        reason: String,
    },
    RegisterFailed {
        reason: String,
    },
    ReceiveFailed(String),
    NotifyFailed(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsupportedPlatform => write!(f, "this platform is not supported yet"),
            Error::Unreadable { what, path, reason } => {
                write!(f, "cannot read {what} from {path}: {reason}")
            }
            Error::Unwritable { what, path, reason } => {
                write!(f, "cannot write {what} to {path}: {reason}")
            }
            Error::InvalidConfig { path, reason } => write!(f, "invalid config {path}: {reason}"),
            Error::ConfigChanged(path) => {
                write!(
                    f,
                    "{path} changed while bifrost was editing it, run the command again"
                )
            }
            Error::InvalidPattern(pattern) => write!(
                f,
                "invalid pattern {pattern:?}: expected host/path without scheme, query or fragment"
            ),
            Error::DuplicateRule(pattern) => write!(f, "a rule for {pattern:?} already exists"),
            Error::RuleNotFound(pattern) => write!(f, "no rule for {pattern:?}"),
            Error::PositionOutOfRange { position, len } => {
                write!(
                    f,
                    "position {position} is out of range, there are {len} rules"
                )
            }
            Error::UnknownBrowser(browser) => write!(f, "unknown browser {browser:?}"),
            Error::UnknownProfile { browser, profile } => {
                write!(f, "browser {browser:?} has no profile {profile:?}")
            }
            Error::UnknownContainer { profile, container } => {
                write!(f, "profile {profile:?} has no container {container}")
            }
            Error::ContainerWithoutProfile => write!(f, "a container needs a profile"),
            Error::InvalidUrl(url) => {
                write!(f, "invalid link {url:?}: expected an http or https URL")
            }
            Error::LaunchFailed { browser, reason } => write!(
                f,
                "cannot open the link in {}: {reason}",
                browser.as_deref().unwrap_or("the system default browser")
            ),
            Error::RegisterFailed { reason } => {
                write!(f, "cannot make bifrost the default browser: {reason}")
            }
            Error::ReceiveFailed(reason) => write!(f, "cannot receive links: {reason}"),
            Error::NotifyFailed(reason) => write!(f, "cannot show a notification: {reason}"),
        }
    }
}

impl std::error::Error for Error {}
