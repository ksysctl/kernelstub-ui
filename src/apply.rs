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
    /// The real kernelstub. Every change asks for an administrator password.
    pub fn system() -> Result<Self, String> {
        let state = env::var_os("XDG_STATE_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/state")))
            .ok_or("Could not find your home folder for backups.")?;
        Ok(Self {
            config: CONFIG_PATH.into(),
            backups: state.join("kernelstub-ui/backups"),
            command: vec!["pkexec".into(), "/usr/bin/kernelstub".into()],
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    fn list(options: &[&str]) -> Vec<String> {
        options.iter().map(|o| (*o).to_owned()).collect()
    }

    /// A stand-in for kernelstub that runs `script` with the config path as `$0`.
    fn fake(folder: &Path, script: &str) -> Kernelstub {
        let config = folder.join("configuration");
        fs::write(
            &config,
            r#"{"default": {"kernel_options": ["quiet", "splash"]}}"#,
        )
        .unwrap();
        let command = ["sh", "-c", script, config.to_str().unwrap()];
        Kernelstub {
            backups: folder.join("state/backups"),
            command: list(&command),
            config,
        }
    }

    const SAVE: &str = r#"printf '{"default": {"kernel_options": "%s"}}' "${1#--options=}" > "$0""#;

    #[test]
    fn saves_and_backs_up() {
        let folder = tempfile::tempdir().unwrap();
        let stub = fake(folder.path(), SAVE);
        stub.apply(&list(&["quiet", "splash"]), &list(&["splash", "nomodeset"]))
            .unwrap();
        let backups = stub.backups();
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].options, ["quiet", "splash"]);
    }

    #[test]
    fn notices_when_nothing_was_saved() {
        let folder = tempfile::tempdir().unwrap();
        let stub = fake(folder.path(), "exit 0");
        let error = stub
            .apply(&list(&["quiet", "splash"]), &list(&["quiet"]))
            .unwrap_err();
        assert!(error.contains("did not save"), "{error}");
    }

    #[test]
    fn reports_refused_authorization() {
        let folder = tempfile::tempdir().unwrap();
        let stub = fake(folder.path(), "exit 126");
        let error = stub
            .apply(&list(&["quiet", "splash"]), &list(&["quiet"]))
            .unwrap_err();
        assert!(error.contains("Not authorized"), "{error}");
    }

    #[test]
    fn stops_if_the_configuration_changed() {
        let folder = tempfile::tempdir().unwrap();
        let stub = fake(folder.path(), SAVE);
        assert!(stub.apply(&list(&["other"]), &list(&["quiet"])).is_err());
        assert!(stub.backups().is_empty());
    }

    #[test]
    fn stops_if_the_backup_fails() {
        let folder = tempfile::tempdir().unwrap();
        let stub = fake(folder.path(), SAVE);
        fs::write(folder.path().join("state"), "in the way").unwrap();
        let error = stub
            .apply(&list(&["quiet", "splash"]), &list(&["quiet"]))
            .unwrap_err();
        assert!(error.contains("nothing was changed"), "{error}");
        assert_eq!(
            saved_options(&stub.read_config().unwrap()).unwrap(),
            ["quiet", "splash"]
        );
    }

    #[test]
    fn clears_the_list_by_deleting() {
        assert_eq!(argument(&list(&["a", "b"]), &[]), "--delete-options=a b");
        assert_eq!(argument(&list(&["a"]), &list(&["b", "c"])), "--options=b c");
    }
}
