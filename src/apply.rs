//! Backs up the configuration, then asks kernelstub to save new options.

use crate::boot::{CONFIG_PATH, saved_options};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    /// Local date and time it was made.
    pub name: String,
    pub options: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Kernelstub {
    config: PathBuf,
    backups: PathBuf,
    command: Vec<String>,
}

impl Kernelstub {
    /// `command` is run with one extra argument holding the new options.
    pub fn new(config: PathBuf, backups: PathBuf, command: Vec<String>) -> Self {
        Self {
            config,
            backups,
            command,
        }
    }

    /// The real kernelstub. Every change asks for an administrator password.
    pub fn system() -> Result<Self, String> {
        let state = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
            .ok_or("Could not find your home folder for backups.")?;
        Ok(Self::new(
            CONFIG_PATH.into(),
            state.join("kernelstub-ui/backups"),
            vec!["pkexec".into(), "/usr/bin/kernelstub".into()],
        ))
    }

    /// Replaces the `expected` saved options with `wanted`.
    pub fn apply(&self, expected: &[String], wanted: &[String]) -> Result<(), String> {
        let config = self.read_config()?;
        if saved_options(&config).map_err(|e| e.to_string())? != expected {
            return Err("The saved options changed in the meantime. Reload and try again.".into());
        }
        self.back_up(&config)?;

        let output = Command::new(&self.command[0])
            .args(&self.command[1..])
            .arg(argument(expected, wanted))
            .output()
            .map_err(|e| format!("Could not run {}: {e}", self.command[0]))?;

        match output.status.code() {
            Some(0) => {}
            // pkexec's own exit codes.
            Some(126 | 127) => return Err("Not authorized. Nothing was changed.".into()),
            _ => {
                let stderr = String::from_utf8_lossy(&output.stderr);
                let reason = stderr.trim().lines().last().unwrap_or("unknown error");
                return Err(format!("kernelstub failed: {reason}"));
            }
        }

        // kernelstub also exits with 0 for some failures, so look at the result.
        let now = saved_options(&self.read_config()?).map_err(|e| e.to_string())?;
        if now == wanted {
            Ok(())
        } else {
            Err("kernelstub did not save the options as requested. Reload to see them.".into())
        }
    }

    /// Available backups, newest first. Unreadable ones are left out.
    pub fn backups(&self) -> Vec<Backup> {
        let Ok(entries) = fs::read_dir(&self.backups) else {
            return Vec::new();
        };
        let mut backups: Vec<_> = entries
            .filter_map(|entry| {
                let path = entry.ok()?.path();
                let name = path
                    .file_name()?
                    .to_str()?
                    .strip_suffix(".json")?
                    .to_owned();
                let options = saved_options(&fs::read_to_string(&path).ok()?).ok()?;
                Some(Backup { name, options })
            })
            .collect();
        backups.sort_by(|a, b| b.name.cmp(&a.name));
        backups
    }

    fn read_config(&self) -> Result<String, String> {
        fs::read_to_string(&self.config)
            .map_err(|e| format!("Could not read {}: {e}", self.config.display()))
    }

    fn back_up(&self, config: &str) -> Result<(), String> {
        let name = jiff::ZonedDateTime::now()
            .strftime("%Y-%m-%d %H:%M:%S%.3f.json")
            .to_string();
        write_new(&self.backups, &name, config)
            .map_err(|e| format!("Could not make a backup, so nothing was changed: {e}"))
    }
}

fn write_new(folder: &Path, name: &str, content: &str) -> std::io::Result<()> {
    fs::create_dir_all(folder)?;
    let mut file = fs::File::create_new(folder.join(name))?;
    file.write_all(content.as_bytes())?;
    file.sync_all()
}

/// `--options` sets the exact list. `--delete-options` would shuffle what is left,
/// so it is only used to clear the list, which `--options` cannot do.
fn argument(expected: &[String], wanted: &[String]) -> String {
    if wanted.is_empty() {
        format!("--delete-options={}", expected.join(" "))
    } else {
        format!("--options={}", wanted.join(" "))
    }
}
