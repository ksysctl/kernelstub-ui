//! Backs up the configuration, then asks kernelstub to save new options.

mod backup;
mod command;
mod kernelstub;

pub use backup::Backup;
pub use kernelstub::{Kernelstub, Outcome, Saved};
