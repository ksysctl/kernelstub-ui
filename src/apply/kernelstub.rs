use super::{Backups, backup, command};
use crate::boot::{CONFIG_PATH, saved_options};
use crate::edit::check_list;
use crate::fl;
use std::path::PathBuf;
use std::{env, fs};

#[derive(Clone, Debug)]
pub struct Kernelstub {
    config: PathBuf,
    backups: PathBuf,
    command: Vec<String>,
}

/// What the configuration says after a change was tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Saved {
    /// The same options as before. This is also the case when the request equals them.
    Unchanged,
    /// The requested options.
    Requested,
    /// Neither the old nor the requested options.
    Different,
    /// The configuration could not be read or understood.
    Unknown,
}

/// How a change went.
#[derive(Clone, Debug)]
pub struct Outcome {
    pub result: Result<(), String>,
    /// What kernelstub printed, then its exit status if it was not 0.
    pub log: String,
    pub saved: Saved,
}

impl Outcome {
    /// A change that stopped before anything could happen.
    pub fn stopped(reason: String) -> Self {
        Self {
            result: Err(reason),
            log: String::new(),
            saved: Saved::Unchanged,
        }
    }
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
            .ok_or_else(|| fl!("error-no-home"))?;
        Ok(Self::new(
            CONFIG_PATH.into(),
            state.join("kernelstub-ui/backups"),
            vec!["/usr/bin/pkexec".into(), "/usr/bin/kernelstub".into()],
        ))
    }

    /// The steps `apply` would take, in order.
    pub fn plan(&self, expected: &[String], wanted: &[String]) -> Vec<String> {
        vec![
            fl!(
                "plan-backup",
                config = self.config.display().to_string(),
                backups = self.backups.display().to_string()
            ),
            fl!(
                "plan-run",
                command = command::display(&self.full_command(expected, wanted))
            ),
            fl!("plan-copy"),
            fl!("plan-rewrite"),
            fl!("plan-save", config = self.config.display().to_string()),
        ]
    }

    /// Replaces the `expected` saved options with `wanted`.
    pub fn apply(&self, expected: &[String], wanted: &[String]) -> Outcome {
        let mut outcome = Outcome::stopped(String::new());
        outcome.result = self.try_apply(expected, wanted, &mut outcome);
        outcome
    }

    fn try_apply(
        &self,
        expected: &[String],
        wanted: &[String],
        outcome: &mut Outcome,
    ) -> Result<(), String> {
        let config = self.read_config().map_err(|e| {
            outcome.saved = Saved::Unknown;
            fl!(
                "error-with-state",
                error = e,
                state = describe(Saved::Unknown)
            )
        })?;
        let saved = saved_options(&config).map_err(|e| {
            outcome.saved = Saved::Unknown;
            fl!(
                "error-with-state",
                error = e.to_string(),
                state = describe(Saved::Unknown)
            )
        })?;
        if saved != expected {
            outcome.saved = Saved::Different;
            return Err(fl!("error-changed"));
        }
        check_list(&saved, wanted)?;
        backup::save(&self.backups, &config)?;

        let finished = command::run(&self.full_command(expected, wanted), &mut outcome.log)?;

        // kernelstub also exits with 0 for some failures, so look at the result.
        let now = self
            .read_config()
            .and_then(|c| saved_options(&c).map_err(|e| e.to_string()));
        outcome.saved = match &now {
            Err(_) => Saved::Unknown,
            Ok(now) if now == expected => Saved::Unchanged,
            Ok(now) if now == wanted => Saved::Requested,
            Ok(_) => Saved::Different,
        };
        let observed = describe(outcome.saved);
        let reason = match finished.code {
            Some(0) if matches!(&now, Ok(now) if now == wanted) => return Ok(()),
            Some(0) => fl!("apply-not-saved"),
            // pkexec uses these itself, but a program it ran may too.
            Some(126 | 127) => fl!("apply-refused"),
            Some(code) => match finished.reason {
                Some(reason) => fl!("apply-failed-reason", reason = reason.trim_end_matches('.')),
                None => fl!("apply-failed-code", code = code),
            },
            None => fl!("apply-stopped"),
        };
        Err(fl!("apply-outcome", reason = reason, state = observed))
    }

    /// Available backups, newest first. Only the newest are read.
    pub fn backups(&self) -> Backups {
        backup::list(&self.backups)
    }

    /// Splits the named backups into readable ones and skipped ones.
    pub fn check_backups(&self, names: &[String]) -> (Vec<String>, Vec<String>) {
        backup::check_with(&self.backups, names, |path| fs::read_to_string(path))
    }

    /// Deletes the named backups. Returns the ones that are left, and what went wrong.
    pub fn delete_backups(&self, names: &[String]) -> (Backups, Result<(), String>) {
        let result = backup::delete(&self.backups, names);
        (self.backups(), result)
    }

    fn full_command(&self, expected: &[String], wanted: &[String]) -> Vec<String> {
        let mut command = self.command.clone();
        command.extend([command::argument(expected, wanted), "-vv".into()]);
        command
    }

    fn read_config(&self) -> Result<String, String> {
        fs::read_to_string(&self.config).map_err(|e| {
            fl!(
                "error-read",
                path = self.config.display().to_string(),
                error = e.to_string()
            )
        })
    }
}

/// What can be said about the saved options, and nothing more.
fn describe(saved: Saved) -> String {
    match saved {
        Saved::Unchanged => fl!("saved-unchanged"),
        Saved::Requested => fl!("saved-requested"),
        Saved::Different => fl!("saved-different"),
        Saved::Unknown => fl!("saved-unknown"),
    }
}
