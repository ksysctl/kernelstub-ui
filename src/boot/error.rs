use crate::fl;
use std::fmt;

#[derive(Debug)]
pub enum Error {
    Read(String, std::io::Error),
    Parse(serde_json::Error),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(path, e) => f.write_str(&fl!(
                "error-read",
                path = path.as_str(),
                error = e.to_string()
            )),
            Self::Parse(e) => f.write_str(&fl!("error-parse", error = e.to_string())),
        }
    }
}

impl std::error::Error for Error {}
