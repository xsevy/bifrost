use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    UnsupportedPlatform,
    Unreadable {
        what: &'static str,
        path: String,
        reason: String,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsupportedPlatform => write!(f, "this platform is not supported yet"),
            Error::Unreadable { what, path, reason } => {
                write!(f, "cannot read {what} from {path}: {reason}")
            }
        }
    }
}

impl std::error::Error for Error {}
