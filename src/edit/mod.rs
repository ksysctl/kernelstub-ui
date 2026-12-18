//! Checks and previews changes before anything is applied.

mod changes;
mod check;
mod conflicts;
mod warnings;

pub use changes::Changes;
pub use check::check_new;
pub use conflicts::{Conflict, Fix, conflicts};

/// Puts a removed option back, after the option it followed when saved.
pub fn put_back(option: &str, saved: &[String], wanted: &[String]) -> Vec<String> {
    let before = saved.iter().take_while(|o| *o != option);
    let position = before
        .filter_map(|o| wanted.iter().position(|w| w == o))
        .last()
        .map_or(0, |i| i + 1);
    let mut wanted = wanted.to_vec();
    wanted.insert(position, option.to_owned());
    wanted
}
