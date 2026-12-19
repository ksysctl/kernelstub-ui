use crate::apply::{Backups, Outcome};
use crate::boot::BootOptions;

/// Everything the user or the system can trigger in the window.
#[derive(Clone, Debug)]
pub enum Message {
    Reload,
    Input(String),
    Add,
    /// Removes the option at this position in the wanted options.
    Remove(usize),
    /// Puts back the option at this position in the saved options.
    PutBack(usize),
    /// Starts dragging the option at this position.
    Drag(usize),
    /// The dragged option is now over this position.
    DragOver(usize),
    Drop,
    /// Uses the options of a suggestion.
    Fix(Vec<String>),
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
    /// The backups that are left (if they could be listed), and what went wrong.
    Deleted(Option<Backups>, Result<(), String>),
    /// Asks before deleting the older backups, once they are checked.
    DeleteOlder,
    /// The older backups that can be read and the ones that cannot, or why they were not checked.
    Checked(Result<(Vec<String>, Vec<String>), String>),
    /// The options and backups read from the system.
    Loaded(Result<BootOptions, String>, Backups),
}
