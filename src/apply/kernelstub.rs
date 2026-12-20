use super::{Backup, backup, command};
use crate::boot::{CONFIG_PATH, saved_options};
use std::path::PathBuf;
use std::{env, fs};

#[derive(Clone, Debug)]
pub struct Kernelstub {
    config: PathBuf,
    backups: PathBuf,
    command: Vec<String>,
}

/// How a change went.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub result: Result<(), String>,
    /// What kernelstub printed.
    pub log: String,
}

impl Kernelstub {
    /// `command` is run with the new options, then `-vv` to print every step.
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

    /// The steps `apply` would take, in order.
    pub fn plan(&self, expected: &[String], wanted: &[String]) -> Vec<String> {
        vec![
            format!(
                "Back up {} to {}",
                self.config.display(),
                self.backups.display()
            ),
            format!(
                "Run: {}",
                command::display(&self.full_command(expected, wanted))
            ),
            "kernelstub copies the current and previous kernels to the EFI partition".into(),
            "kernelstub rewrites their boot entries with the new options".into(),
            format!("kernelstub saves the options in {}", self.config.display()),
        ]
    }

    /// Replaces the `expected` saved options with `wanted`.
    pub fn apply(&self, expected: &[String], wanted: &[String]) -> Outcome {
        let mut log = String::new();
        let result = self.try_apply(expected, wanted, &mut log);
        Outcome { result, log }
    }

    fn try_apply(
        &self,
        expected: &[String],
        wanted: &[String],
        log: &mut String,
    ) -> Result<(), String> {
        let config = self.read_config()?;
        if saved_options(&config).map_err(|e| e.to_string())? != expected {
            return Err("The saved options changed in the meantime. Reload and try again.".into());
        }
        backup::save(&self.backups, &config)?;

        command::run(&self.full_command(expected, wanted), log)?;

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
        backup::list(&self.backups)
    }

    /// Deletes the named backups. Returns the ones that are left, and what went wrong.
    pub fn delete_backups(&self, names: &[String]) -> (Vec<Backup>, Result<(), String>) {
        let result = backup::delete(&self.backups, names);
        (self.backups(), result)
    }

    fn full_command(&self, expected: &[String], wanted: &[String]) -> Vec<String> {
        let mut command = self.command.clone();
        command.extend([command::argument(expected, wanted), "-vv".into()]);
        command
    }

    fn read_config(&self) -> Result<String, String> {
        fs::read_to_string(&self.config)
            .map_err(|e| format!("Could not read {}: {e}", self.config.display()))
    }
}
