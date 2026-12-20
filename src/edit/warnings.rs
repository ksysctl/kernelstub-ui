use super::conflicts::LAST_WINS;
use crate::fl;

/// Points out risky changes.
pub(super) fn warnings(added: &[String], removed: &[String], wanted: &[String]) -> Vec<String> {
    let mut warnings = Vec::new();
    for option in added {
        let key = name(option);
        // `console` is meant to be given more than once.
        if key != "console"
            // Reported as a conflict instead.
            && !LAST_WINS.contains(&key.as_str())
            && wanted.iter().any(|o| o != option && name(o) == key)
        {
            warnings.push(fl!("warn-repeated", key = key.as_str()));
        }
        if matches!(key.as_str(), "init" | "rdinit" | "systemd.unit") {
            warnings.push(fl!("warn-wrong-value", key = key.as_str()));
        }
        if option == "mitigations=off" {
            warnings.push(fl!("warn-mitigations-off"));
        }
    }
    if removed.iter().any(|o| name(o) == "nvidia_drm.modeset")
        && !wanted.iter().any(|o| name(o) == "nvidia_drm.modeset")
    {
        warnings.push(fl!("warn-nvidia-removed"));
    }
    warnings.sort();
    warnings.dedup();
    warnings
}

/// The part before `=`, treating dashes and underscores alike as the kernel does.
pub(super) fn name(option: &str) -> String {
    option.split('=').next().unwrap_or(option).replace('-', "_")
}
