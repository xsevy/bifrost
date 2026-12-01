use std::fmt;

#[derive(Debug)]
pub enum Error {
    Catalog(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Catalog(msg) => write!(f, "browser catalog: {msg}"),
        }
    }
}

impl std::error::Error for Error {}
