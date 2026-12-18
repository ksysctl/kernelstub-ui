//! Compares the options kernelstub has saved with those this session started with.

use serde::Deserialize;
use std::{fmt, fs, path::Path};

pub const CONFIG_PATH: &str = "/etc/kernelstub/configuration";
pub const CMDLINE_PATH: &str = "/proc/cmdline";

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configured {
    pub option: String,
    /// Whether this session was started with the option.
    pub active: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BootOptions {
    /// Saved in kernelstub.
    pub configured: Vec<Configured>,
    /// Added by kernelstub itself to every boot entry.
    pub system: Vec<String>,
    /// In use now, but not saved: typed at the boot menu, or since removed.
    pub unsaved: Vec<String>,
}

impl BootOptions {
    pub fn load() -> Result<Self, Error> {
        Self::parse(&read(CONFIG_PATH)?, &read(CMDLINE_PATH)?)
    }

    pub fn parse(config: &str, cmdline: &str) -> Result<Self, Error> {
        let saved = saved_options(config)?;
        let running = split(cmdline);

        let (system, unsaved) = running
            .iter()
            .filter(|option| !saved.contains(option))
            .cloned()
            .partition(|option| is_system(option));
        let configured = saved
            .into_iter()
            .map(|option| Configured {
                active: running.contains(&option),
                option,
            })
            .collect();

        Ok(Self {
            configured,
            system,
            unsaved,
        })
    }

    pub fn restart_needed(&self) -> bool {
        self.configured.iter().any(|c| !c.active)
    }
}

/// The options stored in a kernelstub configuration file, in order.
pub fn saved_options(config: &str) -> Result<Vec<String>, Error> {
    let file: ConfigFile = serde_json::from_str(config).map_err(Error::Parse)?;
    Ok(match file.user.unwrap_or(file.default).kernel_options {
        RawOptions::List(list) => list.iter().flat_map(|entry| split(entry)).collect(),
        RawOptions::Line(line) => split(&line),
    })
}

fn read(path: &str) -> Result<String, Error> {
    fs::read_to_string(Path::new(path)).map_err(|e| Error::Read(path.to_owned(), e))
}

pub(crate) fn is_system(option: &str) -> bool {
    option == "ro" || option.starts_with("root=") || option.starts_with("initrd=")
}

/// Splits on whitespace outside double quotes, as the kernel does.
pub fn split(line: &str) -> Vec<String> {
    let mut quoted = false;
    line.split(|c: char| {
        if c == '"' {
            quoted = !quoted;
        }
        c.is_whitespace() && !quoted
    })
    .filter(|part| !part.is_empty())
    .map(str::to_owned)
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"{
        "default": {"kernel_options": ["quiet", "splash"]},
        "user": {"kernel_options": ["loglevel=0", "nvidia-drm.modeset=1"]}
    }"#;

    #[test]
    fn sorts_options_by_origin() {
        let cmdline = "initrd=\\EFI\\x\\initrd.img root=UUID=abc ro loglevel=0 nomodeset\n";
        let boot = BootOptions::parse(CONFIG, cmdline).unwrap();
        assert_eq!(
            boot.configured,
            [
                Configured {
                    option: "loglevel=0".into(),
                    active: true
                },
                Configured {
                    option: "nvidia-drm.modeset=1".into(),
                    active: false
                },
            ]
        );
        assert_eq!(
            boot.system,
            ["initrd=\\EFI\\x\\initrd.img", "root=UUID=abc", "ro"]
        );
        assert_eq!(boot.unsaved, ["nomodeset"]);
        assert!(boot.restart_needed());
    }

    #[test]
    fn uses_defaults_without_a_user_section() {
        let config = r#"{"default": {"kernel_options": ["quiet"]}}"#;
        let boot = BootOptions::parse(config, "quiet").unwrap();
        assert_eq!(boot.configured.len(), 1);
        assert!(!boot.restart_needed());
    }

    #[test]
    fn accepts_the_old_string_format() {
        let config = r#"{"default": {"kernel_options": "quiet  splash"}}"#;
        let boot = BootOptions::parse(config, "quiet splash").unwrap();
        assert_eq!(boot.configured.len(), 2);
    }

    #[test]
    fn keeps_quoted_values_together() {
        assert_eq!(
            split(r#"a dyndbg="file x +p" b"#),
            ["a", r#"dyndbg="file x +p""#, "b"]
        );
    }

    #[test]
    fn reports_invalid_configuration() {
        assert!(matches!(BootOptions::parse("{", ""), Err(Error::Parse(_))));
    }
}
