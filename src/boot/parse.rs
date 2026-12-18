/// Splits on whitespace outside double quotes, as the kernel does.
pub fn split(line: &str) -> Vec<String> {
    let mut quoted = false;
    line.split(|c: char| {
        if c == '"' {
            quoted = !quoted;
        }
        c.is_whitespace() && !quoted
    })
    .filter(|part| !part.is_empty())
    .map(str::to_owned)
    .collect()
}

/// Whether kernelstub sets the option itself.
pub(crate) fn is_system(option: &str) -> bool {
    option == "ro" || option.starts_with("root=") || option.starts_with("initrd=")
}
