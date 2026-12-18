use super::conflicts::LAST_WINS;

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
    warnings
}

/// The part before `=`, treating dashes and underscores alike as the kernel does.
pub(super) fn name(option: &str) -> String {
    option.split('=').next().unwrap_or(option).replace('-', "_")
}
