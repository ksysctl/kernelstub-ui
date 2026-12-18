use std::process::Command;

/// Runs `command`, waits for it to finish and adds what it printed to `log`.
pub(super) fn run(command: &[String], log: &mut String) -> Result<(), String> {
    let output = Command::new(&command[0])
        .args(&command[1..])
        .output()
        .map_err(|e| format!("Could not run {}: {e}", command[0]))?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    log.push_str(&stderr);
    log.push_str(&String::from_utf8_lossy(&output.stdout));

    match output.status.code() {
        Some(0) => Ok(()),
        // pkexec's own exit codes.
        Some(126 | 127) => Err("Not authorized. Nothing was changed.".into()),
        _ => {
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

/// Writes a command the way it would be typed in a terminal.
pub(super) fn display(command: &[String]) -> String {
    let quote = |part: &String| {
        if part.contains(|c: char| c.is_whitespace() || "\"'\\$`*?;&|<>()[]{}#~!".contains(c)) {
            format!("'{}'", part.replace('\'', r"'\''"))
        } else {
            part.clone()
        }
    };
    command.iter().map(quote).collect::<Vec<_>>().join(" ")
}
