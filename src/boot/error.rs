use std::fmt;

#[derive(Debug)]
pub enum Error {
    Read(String, std::io::Error),
    Parse(serde_json::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(path, e) => write!(f, "Could not read {path}: {e}"),
            Self::Parse(e) => write!(f, "The kernelstub configuration is not valid: {e}"),
        }
    }
}

impl std::error::Error for Error {}
