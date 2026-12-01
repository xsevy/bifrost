use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnsupportedPlatform,
    UnreadableProfiles { path: String, reason: String },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsupportedPlatform => write!(f, "this platform is not supported yet"),
            Error::UnreadableProfiles { path, reason } => {
                write!(f, "cannot read profiles from {path}: {reason}")
            }
        }
    }
}

impl std::error::Error for Error {}
