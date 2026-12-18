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
    } else if option.is_empty()
        || option.starts_with(['-', '='])
        || !option.chars().all(|c| c.is_ascii_graphic())
    {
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
