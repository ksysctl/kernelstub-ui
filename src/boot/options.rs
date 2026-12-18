use super::{CONFIG_PATH, Error, is_system, saved_options, split};
use std::fs;

const CMDLINE_PATH: &str = "/proc/cmdline";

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
    /// Whether this session was started with them in a different order.
    pub reordered: bool,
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

        let reordered = !saved
            .iter()
            .filter(|option| running.contains(option))
            .eq(running.iter().filter(|option| saved.contains(option)));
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
            reordered,
            system,
            unsaved,
        })
    }

    pub fn restart_needed(&self) -> bool {
        self.reordered || self.configured.iter().any(|c| !c.active)
    }
}

fn read(path: &str) -> Result<String, Error> {
    fs::read_to_string(path).map_err(|e| Error::Read(path.to_owned(), e))
}
