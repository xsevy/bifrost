use std::fmt;

#[derive(Debug)]
pub enum Error {
    UnsupportedPlatform,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnsupportedPlatform => write!(f, "this platform is not supported yet"),
        }
    }
}

impl std::error::Error for Error {}
