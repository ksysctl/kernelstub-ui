//! The kernelstub configuration file.

use super::{Error, split};
use serde::Deserialize;

pub const CONFIG_PATH: &str = "/etc/kernelstub/configuration";

#[derive(Deserialize)]
struct ConfigFile {
    default: Section,
    /// kernelstub falls back to `default` when this is missing.
    user: Option<Section>,
}

#[derive(Deserialize)]
struct Section {
    kernel_options: RawOptions,
}

/// Old or vendor-supplied files store one string instead of a list.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawOptions {
    List(Vec<String>),
    Line(String),
}

/// The options stored in a kernelstub configuration file, in order.
pub fn saved_options(config: &str) -> Result<Vec<String>, Error> {
    let file: ConfigFile = serde_json::from_str(config).map_err(Error::Parse)?;
    Ok(match file.user.unwrap_or(file.default).kernel_options {
        RawOptions::List(list) => list.iter().flat_map(|entry| split(entry)).collect(),
        RawOptions::Line(line) => split(&line),
    })
}
