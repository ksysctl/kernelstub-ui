use crate::boot::saved_options;
use std::fs;
use std::io::{ErrorKind, Write};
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

/// Deletes the named backups. Ones that are already gone are fine.
pub(super) fn delete(folder: &Path, names: &[String]) -> Result<(), String> {
    for name in names {
        match fs::remove_file(folder.join(format!("{name}.json"))) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                return Err(format!("Could not delete the backup {name}: {e}"));
            }
            _ => {}
        }
    }
    Ok(())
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
    fs::create_dir_all(folder)?;
    let mut file = fs::File::create_new(folder.join(name))?;
    file.write_all(content.as_bytes())?;
    file.sync_all()
}
