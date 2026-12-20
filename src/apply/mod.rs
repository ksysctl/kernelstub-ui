//! Backs up the configuration, then asks kernelstub to save new options.

mod backup;
mod command;
mod kernelstub;

pub use backup::{Backup, Backups, SHOWN, check_with, list_entries, list_with};
pub use kernelstub::{Kernelstub, Outcome, Saved};
