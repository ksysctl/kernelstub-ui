use crate::fl;
use std::process::Command;

/// How a command that started ended.
pub(super) struct Finished {
    /// `None` if a signal stopped it.
    pub code: Option<i32>,
    /// The last line it printed to stderr.
    pub reason: Option<String>,
}

/// Runs `command`, waits for it to finish and adds what it printed to `log`.
/// `Err` means it could not be started, so it did nothing.
pub(super) fn run(command: &[String], log: &mut String) -> Result<Finished, String> {
    let output = Command::new(&command[0])
        .args(&command[1..])
        .output()
        .map_err(|e| {
            fl!(
                "error-run",
                command = command[0].as_str(),
                error = e.to_string()
            )
        })?;

    let stderr = String::from_utf8_lossy(&output.stderr);
    log.push_str(&stderr);
    log.push_str(&String::from_utf8_lossy(&output.stdout));
    let code = output.status.code();
    if code != Some(0) {
        if !log.is_empty() && !log.ends_with('\n') {
            log.push('\n');
        }
        match code {
            Some(code) => log.push_str(&format!("Exit status: {code}\n")),
            None => log.push_str("Stopped by a signal\n"),
        }
    }
    let reason = stderr.trim().lines().last().map(str::to_owned);
    Ok(Finished { code, reason })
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
