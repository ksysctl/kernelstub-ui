use crate::boot::saved_options;
use std::fs;
use std::io::{ErrorKind, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    /// Local date and time it was made.
    pub name: String,
    pub options: Vec<String>,
}

/// Available backups, newest first. Unreadable ones are left out.
pub(super) fn list(folder: &Path) -> Vec<Backup> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut backups: Vec<_> = entries
        .filter_map(|entry| {
            let entry = entry.ok()?;
            // Not following links: only plain files are read.
            if !entry.file_type().ok()?.is_file() {
                return None;
            }
            let path = entry.path();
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

/// Deletes the named backups. Ones that are already gone are fine. Nothing is
/// deleted if a name is not a plain file name. The others are tried even if one fails.
pub(super) fn delete(folder: &Path, names: &[String]) -> Result<(), String> {
    if let Some(name) = names.iter().find(|name| !valid_name(name)) {
        return Err(format!(
            "{name:?} is not a backup name, so nothing was deleted."
        ));
    }
    let failed: Vec<_> = names
        .iter()
        .filter_map(
            |name| match fs::remove_file(folder.join(format!("{name}.json"))) {
                Err(e) if e.kind() != ErrorKind::NotFound => Some(format!("{name} ({e})")),
                _ => None,
            },
        )
        .collect();
    if failed.is_empty() {
        Ok(())
    } else {
        Err(format!("Could not delete: {}", failed.join(", ")))
    }
}

fn valid_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\0']) && name != "." && name != ".."
}

/// Saves a copy of the configuration, named after the current time.
pub(super) fn save(folder: &Path, config: &str) -> Result<(), String> {
    let name = jiff::ZonedDateTime::now()
        .strftime("%Y-%m-%d %H:%M:%S%.3f.json")
        .to_string();
    write_new(folder, &name, config)
        .map_err(|e| format!("Could not make a backup, so nothing was changed: {e}"))
}

fn write_new(folder: &Path, name: &str, content: &str) -> std::io::Result<()> {
    // Private to the user. Folders that already exist are left as they are.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(folder)?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(folder.join(name))?;
    file.write_all(content.as_bytes())?;
    file.sync_all()
}
