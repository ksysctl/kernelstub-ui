//! Checks and previews changes before anything is applied.

mod changes;
mod check;
mod conflicts;
mod rows;
mod warnings;

pub use changes::Changes;
pub use check::{check_list, check_new};
pub use conflicts::{Conflict, Fix, conflicts};
pub use rows::{Row, put_back, rows};
