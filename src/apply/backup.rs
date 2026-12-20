use crate::boot::saved_options;
use crate::fl;
use std::fs;
use std::io::{self, ErrorKind, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::Path;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Backup {
    /// Local date and time it was made.
    pub name: String,
    pub options: Vec<String>,
}

/// How many of the newest backups are read and shown.
pub const SHOWN: usize = 5;

/// The backups folder, read lazily.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Backups {
    /// The newest usable backups, at most `SHOWN`, newest first.
    pub newest: Vec<Backup>,
    /// Names of older backups that were not read yet.
    pub older: Vec<String>,
    /// Names that were read but are unreadable or malformed.
    pub skipped: Vec<String>,
    /// Why the folder could not be listed, if it exists but cannot be read.
    pub problem: Option<String>,
}

impl Backups {
    pub fn is_empty(&self) -> bool {
        self.newest.is_empty() && self.older.is_empty() && self.skipped.is_empty()
    }
}

/// Available backups. Only names are listed, then files are read from the newest until
/// `SHOWN` usable ones are found. A missing folder is empty.
pub(super) fn list(folder: &Path) -> Backups {
    list_with(folder, read_backup)
}

/// Like `list`, reading file contents with `read`.
pub fn list_with(folder: &Path, read: impl FnMut(&Path) -> io::Result<String>) -> Backups {
    match fs::read_dir(folder) {
        Ok(entries) => list_entries(folder, entries, read),
        Err(e) if e.kind() == ErrorKind::NotFound => Backups::default(),
        Err(e) => Backups {
            problem: Some(fl!(
                "error-read",
                path = folder.display().to_string(),
                error = e.to_string()
            )),
            ..Backups::default()
        },
    }
}

/// Like `list_with`, for the entries of the folder. Errors while going through them are
/// reported, and what was found before is kept.
pub fn list_entries(
    folder: &Path,
    entries: impl Iterator<Item = io::Result<fs::DirEntry>>,
    mut read: impl FnMut(&Path) -> io::Result<String>,
) -> Backups {
    let mut names = Vec::new();
    let mut skipped = Vec::new();
    let mut problem = None;
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => {
                problem = Some(fl!(
                    "error-read-all",
                    path = folder.display().to_string(),
                    error = e.to_string()
                ));
                continue;
            }
        };
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let Some(name) = name.strip_suffix(".json") else {
            continue;
        };
        // Not following links: only plain files are read.
        match entry.file_type() {
            Ok(kind) if kind.is_file() => names.push(name.to_owned()),
            Ok(_) => {}
            Err(_) => skipped.push(name.to_owned()),
        }
    }
    names.sort_by(|a, b| b.cmp(a));
    let mut backups = Backups {
        skipped,
        problem,
        ..Backups::default()
    };
    let mut names = names.into_iter();
    while backups.newest.len() < SHOWN {
        let Some(name) = names.next() else { break };
        match read_options(folder, &name, &mut read) {
            Some(options) => backups.newest.push(Backup { name, options }),
            None => backups.skipped.push(name),
        }
    }
    backups.older = names.collect();
    backups
}

fn read_options(
    folder: &Path,
    name: &str,
    read: &mut impl FnMut(&Path) -> io::Result<String>,
) -> Option<Vec<String>> {
    let path = folder.join(format!("{name}.json"));
    saved_options(&read(&path).ok()?).ok()
}

/// Splits the named backups into the ones that can be read and the ones that cannot.
pub fn check_with(
    folder: &Path,
    names: &[String],
    mut read: impl FnMut(&Path) -> io::Result<String>,
) -> (Vec<String>, Vec<String>) {
    names
        .iter()
        .cloned()
        .partition(|name| valid_name(name) && read_options(folder, name, &mut read).is_some())
}

/// Deletes the named backups. Ones that are already gone are fine. Nothing is
/// deleted if a name is not a plain file name. The others are tried even if one fails.
pub(super) fn delete(folder: &Path, names: &[String]) -> Result<(), String> {
    if let Some(name) = names.iter().find(|name| !valid_name(name)) {
        return Err(fl!("backup-bad-name", name = format!("{name:?}")));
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
        Err(fl!("backup-delete-failed", list = failed.join(", ")))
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
    write_new(folder, &name, config).map_err(|e| fl!("backup-save-failed", error = e.to_string()))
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

/// Reads a backup. The file is opened without following links or waiting on special files,
/// and must be a plain file once open, so a backup replaced after listing is not read.
pub(super) fn read_backup(path: &Path) -> io::Result<String> {
    let mut file = fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)?;
    if !file.metadata()?.is_file() {
        return Err(io::Error::other("not a plain file"));
    }
    let mut content = String::new();
    file.read_to_string(&mut content)?;
    Ok(content)
}
