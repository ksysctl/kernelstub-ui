use crate::boot::is_system;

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
