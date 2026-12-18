use std::process::Command;

/// Runs `command` with one more argument and waits for it to finish.
pub(super) fn run(command: &[String], argument: &str) -> Result<(), String> {
    let output = Command::new(&command[0])
        .args(&command[1..])
        .arg(argument)
        .output()
        .map_err(|e| format!("Could not run {}: {e}", command[0]))?;

    match output.status.code() {
        Some(0) => Ok(()),
        // pkexec's own exit codes.
        Some(126 | 127) => Err("Not authorized. Nothing was changed.".into()),
        _ => {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let reason = stderr.trim().lines().last().unwrap_or("unknown error");
            Err(format!("kernelstub failed: {reason}"))
        }
    }
}

/// `--options` sets the exact list. `--delete-options` would shuffle what is left,
/// so it is only used to clear the list, which `--options` cannot do.
pub(super) fn argument(expected: &[String], wanted: &[String]) -> String {
    if wanted.is_empty() {
        format!("--delete-options={}", expected.join(" "))
    } else {
        format!("--options={}", wanted.join(" "))
    }
}
