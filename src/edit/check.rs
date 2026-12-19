use crate::boot::{is_system, matching};

/// Explains why an option cannot be added, if so.
pub fn check_new(option: &str, wanted: &[String]) -> Result<(), String> {
    if wanted.iter().any(|o| o == option) {
        Err(duplicate(option))
    } else {
        check_option(option)
    }
}

/// Explains why a whole list cannot be set. Options that are still in `saved` pass as they are,
/// one for one. The others follow the same rules as `check_new`, so a copy of an option
/// is not accepted. Distinct values of the same key are fine.
pub fn check_list(saved: &[String], wanted: &[String]) -> Result<(), String> {
    for (j, (option, pair)) in wanted.iter().zip(matching(wanted, saved)).enumerate() {
        if pair.is_some() {
            continue;
        }
        if wanted
            .iter()
            .enumerate()
            .any(|(k, o)| k != j && o == option)
        {
            return Err(duplicate(option));
        }
        check_option(option)?;
    }
    Ok(())
}

fn duplicate(option: &str) -> String {
    format!("{option} is already in the list.")
}

/// The syntax and managed-option rules for one option.
fn check_option(option: &str) -> Result<(), String> {
    if is_system(option) {
        Err(format!(
            "{option} is managed by the system and cannot be set here."
        ))
    } else if option.contains('"') {
        Err(format!("{option} has quotes, which are not supported."))
    } else if option.is_empty()
        || option.starts_with(['-', '='])
        || !option.chars().all(|c| c.is_ascii_graphic())
    {
        Err(format!("{option} is not a valid kernel option."))
    } else {
        Ok(())
    }
}
