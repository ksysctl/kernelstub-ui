//! Compares the options kernelstub has saved with those this session started with.

mod config;
mod error;
mod matching;
mod options;
mod parse;

pub use config::{CONFIG_PATH, saved_options};
pub use error::Error;
pub use matching::{matching, reordered};
pub use options::{BootOptions, Configured};
pub(crate) use parse::is_system;
pub use parse::split;
