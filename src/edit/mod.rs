//! Checks and previews changes before anything is applied.

mod changes;
mod check;
mod warnings;

pub use changes::Changes;
pub use check::check_new;

/// Puts a removed option back, in its saved position.
pub fn put_back(option: &str, saved: &[String], wanted: &[String]) -> Vec<String> {
    let kept = saved.iter().filter(|o| *o == option || wanted.contains(o));
    let new = wanted.iter().filter(|o| !saved.contains(o));
    kept.chain(new).cloned().collect()
}
