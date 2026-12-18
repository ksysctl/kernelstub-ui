use crate::apply::{Backup, Outcome};

/// Everything the user or the system can trigger in the window.
#[derive(Clone, Debug)]
pub enum Message {
    Reload,
    Input(String),
    Add,
    Remove(String),
    PutBack(String),
    Restore(Vec<String>),
    Discard,
    Review,
    Cancel,
    Apply,
    ShowDetails(bool),
    ExpandDetails(bool),
    Applied(Outcome),
    /// Asks before deleting the named backups.
    Delete(Vec<String>),
    ConfirmDelete,
    /// The backups that are left.
    Deleted(Result<Vec<Backup>, String>),
}
