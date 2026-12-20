/// What the confirmation is about.
#[derive(Debug, PartialEq, Eq)]
pub enum Review {
    /// The pending changes.
    Draft,
    /// The options of a backup, which leave the pending changes alone until applied.
    Restore(Vec<String>),
}

/// What the window is doing besides showing the options.
#[derive(Debug, PartialEq, Eq)]
pub enum Activity {
    Idle,
    Reviewing(Review),
    /// Names of the backups to delete once confirmed.
    ConfirmingDelete(Vec<String>),
    Applying,
    Deleting,
    /// Reading the options and backups.
    Loading,
    /// Reading older backups before asking to delete them.
    CheckingBackups,
}
