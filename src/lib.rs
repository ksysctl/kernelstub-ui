//! Reads, explains and changes kernelstub's boot options.

pub mod app;
pub mod apply;
pub mod boot;
pub mod describe;
pub mod edit;
pub mod localize;

/// Set in `Cargo.toml` only.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
