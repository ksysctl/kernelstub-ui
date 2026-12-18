//! Checks and previews changes before anything is applied.

use crate::boot::is_system;

/// The difference between the saved options and the wanted ones.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Changes {
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub warnings: Vec<String>,
}

impl Changes {
    pub fn between(saved: &[String], wanted: &[String]) -> Self {
        let missing_from = |from: &[String], other: &[String]| -> Vec<String> {
            from.iter()
                .filter(|o| !other.contains(o))
                .cloned()
                .collect()
        };
        let added = missing_from(wanted, saved);
        let removed = missing_from(saved, wanted);

        let mut warnings = Vec::new();
        for option in &added {
            let key = name(option);
            // `console` is meant to be given more than once.
            if key != "console" && wanted.iter().any(|o| o != option && name(o) == key) {
                warnings.push(format!(
                    "{key} is set more than once; usually the last one wins."
                ));
            }
            if matches!(key.as_str(), "init" | "rdinit" | "systemd.unit") {
                warnings.push(format!(
                    "A wrong {key} value can stop the system from starting."
                ));
            }
            if option == "mitigations=off" {
                warnings.push("mitigations=off makes the computer less secure.".into());
            }
        }
        if removed.iter().any(|o| name(o) == "nvidia_drm.modeset")
            && !wanted.iter().any(|o| name(o) == "nvidia_drm.modeset")
        {
            warnings.push("Without nvidia-drm.modeset the desktop may not start on NVIDIA.".into());
        }
        warnings.sort();
        warnings.dedup();
        Self {
            added,
            removed,
            warnings,
        }
    }
}

/// The part before `=`, treating dashes and underscores alike as the kernel does.
fn name(option: &str) -> String {
    option.split('=').next().unwrap_or(option).replace('-', "_")
}

/// Explains why an option cannot be added, if so.
pub fn check_new(option: &str, wanted: &[String]) -> Result<(), String> {
    if wanted.iter().any(|o| o == option) {
        Err(format!("{option} is already in the list."))
    } else if is_system(option) {
        Err(format!(
            "{option} is managed by the system and cannot be set here."
        ))
    } else if option.contains('"') {
        Err("Options with quotes are not supported.".into())
    } else if option.starts_with(['-', '=']) || !option.chars().all(|c| c.is_ascii_graphic()) {
        Err(format!("{option} is not a valid kernel option."))
    } else {
        Ok(())
    }
}

/// Puts a removed option back, in its saved position.
pub fn put_back(option: &str, saved: &[String], wanted: &[String]) -> Vec<String> {
    let kept = saved.iter().filter(|o| *o == option || wanted.contains(o));
    let new = wanted.iter().filter(|o| !saved.contains(o));
    kept.chain(new).cloned().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(options: &[&str]) -> Vec<String> {
        options.iter().map(|o| (*o).to_owned()).collect()
    }

    #[test]
    fn finds_added_and_removed() {
        let changes = Changes::between(&list(&["a", "b"]), &list(&["b", "c"]));
        assert_eq!(changes.added, ["c"]);
        assert_eq!(changes.removed, ["a"]);
        assert!(changes.warnings.is_empty());
    }

    #[test]
    fn warns_about_risky_changes() {
        let warnings = |saved: &[&str], wanted: &[&str]| {
            Changes::between(&list(saved), &list(wanted)).warnings.len()
        };
        assert_eq!(warnings(&["loglevel=0"], &["loglevel=0", "loglevel=3"]), 1);
        assert_eq!(warnings(&[], &["console=tty0", "console=ttyS0"]), 0);
        assert_eq!(warnings(&[], &["init=/bin/sh"]), 1);
        assert_eq!(warnings(&["nvidia-drm.modeset=1"], &[]), 1);
    }

    #[test]
    fn rejects_unsafe_options() {
        for bad in [
            "root=/dev/sda1",
            "initrd=x",
            "ro",
            "quiet",
            "-x",
            "=1",
            "a=\"b\"",
            "a\u{7}",
        ] {
            assert!(check_new(bad, &list(&["quiet"])).is_err(), "{bad}");
        }
        assert!(check_new("nomodeset", &list(&["quiet"])).is_ok());
    }

    #[test]
    fn puts_options_back_in_place() {
        let wanted = put_back("b", &list(&["a", "b", "c"]), &list(&["a", "c", "new"]));
        assert_eq!(wanted, ["a", "b", "c", "new"]);
    }
}
