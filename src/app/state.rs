use super::{Activity, Message, Review};
use crate::apply::{Backup, Kernelstub, Outcome, Saved};
use crate::boot::{BootOptions, is_system, split};
use crate::edit::{Conflict, check_list, check_new, conflicts, put_back, rows};

/// What the window shows, without any drawing.
#[derive(Debug)]
pub struct State {
    pub boot: Result<BootOptions, String>,
    pub backups: Vec<Backup>,
    /// The saved options with the user's pending changes.
    pub wanted: Vec<String>,
    /// Saved positions the user removed. Only a hint for which of equal options it was.
    pub removed: Vec<usize>,
    /// Conflicts in `wanted`. They stay the same during a drag, so the rows do not jump.
    pub conflicts: Vec<Conflict>,
    /// Position in `wanted` of the option being dragged.
    pub dragging: Option<usize>,
    pub input: String,
    pub notice: Option<String>,
    /// What kernelstub printed during the last change.
    pub log: String,
    /// Whether the last change failed after the saved options may have changed.
    pub reload_offered: bool,
    pub show_details: bool,
    /// Whether the details box is tall.
    pub expand_details: bool,
    pub activity: Activity,
}

/// Work to do in the background.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    Apply {
        saved: Vec<String>,
        wanted: Vec<String>,
    },
    DeleteBackups(Vec<String>),
}

impl State {
    pub fn new(boot: Result<BootOptions, String>, backups: Vec<Backup>) -> Self {
        let mut state = Self {
            boot,
            backups,
            wanted: Vec::new(),
            removed: Vec::new(),
            conflicts: Vec::new(),
            dragging: None,
            input: String::new(),
            notice: None,
            log: String::new(),
            reload_offered: false,
            show_details: false,
            expand_details: false,
            activity: Activity::Idle,
        };
        state.wanted = state.saved();
        state.conflicts = conflicts(&state.wanted);
        state
    }

    /// Reads the current options and backups from the system.
    pub fn load() -> Self {
        Self::new(
            BootOptions::load().map_err(|e| e.to_string()),
            Kernelstub::system()
                .map(|k| k.backups())
                .unwrap_or_default(),
        )
    }

    pub fn saved(&self) -> Vec<String> {
        self.boot.as_ref().map_or_else(
            |_| Vec::new(),
            |boot| boot.configured.iter().map(|c| c.option.clone()).collect(),
        )
    }

    pub fn changed(&self) -> bool {
        self.wanted != self.saved()
    }

    /// The options being reviewed: the pending changes or the backup to restore.
    pub fn reviewed(&self) -> Option<&[String]> {
        match &self.activity {
            Activity::Reviewing(Review::Draft) => Some(&self.wanted),
            Activity::Reviewing(Review::Restore(options)) => Some(options),
            _ => None,
        }
    }

    /// Whether kernelstub is running. Nothing may change meanwhile.
    pub fn busy(&self) -> bool {
        matches!(self.activity, Activity::Applying | Activity::Deleting)
    }

    /// Whether a confirmation is open.
    pub fn dialog_open(&self) -> bool {
        matches!(
            self.activity,
            Activity::Reviewing(_) | Activity::ConfirmingDelete(_)
        )
    }

    /// The names of the backups waiting for confirmation to be deleted.
    pub fn deleting(&self) -> &[String] {
        match &self.activity {
            Activity::ConfirmingDelete(names) => names,
            _ => &[],
        }
    }

    pub fn update(&mut self, message: Message) -> Option<Request> {
        if self.busy()
            && !matches!(
                message,
                Message::ShowDetails(_)
                    | Message::ExpandDetails(_)
                    | Message::Applied(_)
                    | Message::Deleted(..)
            )
        {
            return None;
        }
        // A completion only counts for the operation it belongs to.
        let stale = match message {
            Message::Applied(_) => self.activity != Activity::Applying,
            Message::Deleted(..) => self.activity != Activity::Deleting,
            _ => false,
        };
        if stale {
            return None;
        }
        // A dialog only takes its own actions, so what is applied is what was reviewed.
        if self.dialog_open()
            && !matches!(
                message,
                Message::Apply
                    | Message::Cancel
                    | Message::ConfirmDelete
                    | Message::ShowDetails(_)
                    | Message::ExpandDetails(_)
            )
        {
            return None;
        }
        if !matches!(
            message,
            Message::ShowDetails(_)
                | Message::ExpandDetails(_)
                | Message::Drag(_)
                | Message::DragOver(_)
        ) {
            self.notice = None;
        }
        // Anything else ends a drag, as it may change the positions.
        let dragging = self.dragging.take();
        match message {
            Message::Reload | Message::Discard => self.reload(),
            Message::Input(input) => self.input = input,
            Message::Add => self.add_input(),
            Message::Remove(position) if self.is_managed(position) => {}
            Message::Remove(position) if position < self.wanted.len() => {
                let rows = rows(&self.saved(), &self.wanted, &self.removed);
                let saved = rows.iter().find(|r| r.wanted == Some(position));
                if let Some(saved) = saved.and_then(|r| r.saved) {
                    self.removed.push(saved);
                }
                self.wanted.remove(position);
            }
            Message::Remove(_) => {}
            Message::PutBack(position) => {
                self.wanted = put_back(position, &self.saved(), &self.wanted, &self.removed);
                self.removed.retain(|&i| i != position);
            }
            Message::Drag(position) if self.is_managed(position) => {}
            Message::Drag(position) => self.dragging = Some(position),
            Message::DragOver(position) => {
                if let Some(from) = dragging {
                    let option = self.wanted.remove(from);
                    self.wanted.insert(position, option);
                    self.dragging = Some(position);
                }
            }
            Message::Drop => {}
            Message::Fix(options) => self.replace(options),
            Message::Restore(options) => self.restore(options),
            Message::ShowDetails(show) => self.show_details = show,
            Message::ExpandDetails(expand) => self.expand_details = expand,
            Message::Review => self.activity = Activity::Reviewing(Review::Draft),
            Message::Cancel => self.activity = Activity::Idle,
            // Only a review can be applied, and only once.
            Message::Apply => match std::mem::replace(&mut self.activity, Activity::Applying) {
                Activity::Reviewing(review) => {
                    // The reviewed options are kept as pending changes in case this fails.
                    if let Review::Restore(options) = review {
                        self.replace(options);
                        self.conflicts = conflicts(&self.wanted);
                    }
                    self.reload_offered = false;
                    return Some(Request::Apply {
                        saved: self.saved(),
                        wanted: self.wanted.clone(),
                    });
                }
                other => self.activity = other,
            },
            Message::Applied(outcome) => self.finish(outcome),
            Message::Delete(names) => self.activity = Activity::ConfirmingDelete(names),
            Message::ConfirmDelete => {
                match std::mem::replace(&mut self.activity, Activity::Deleting) {
                    Activity::ConfirmingDelete(names) => {
                        return Some(Request::DeleteBackups(names));
                    }
                    other => self.activity = other,
                }
            }
            Message::Deleted(backups, result) => {
                self.activity = Activity::Idle;
                if let Some(backups) = backups {
                    self.backups = backups;
                }
                if let Err(reason) = result {
                    self.notice = Some(reason);
                }
            }
        }
        if self.dragging.is_none() {
            self.conflicts = conflicts(&self.wanted);
        }
        None
    }

    /// Keeps what is being typed and how details are shown, and the log of a failed change.
    fn reload(&mut self) {
        let input = std::mem::take(&mut self.input);
        let log = if self.reload_offered {
            std::mem::take(&mut self.log)
        } else {
            String::new()
        };
        *self = Self {
            input,
            log,
            show_details: self.show_details,
            expand_details: self.expand_details,
            ..Self::load()
        };
    }

    /// Whether the option at this position is a managed one that is already saved.
    pub fn is_managed(&self, position: usize) -> bool {
        let saved = self.saved();
        rows(&saved, &self.wanted, &self.removed)
            .iter()
            .any(|r| r.wanted == Some(position) && r.saved.is_some() && is_system(&r.option))
    }

    fn add_input(&mut self) {
        let mut wanted = self.wanted.clone();
        for option in split(&self.input) {
            if let Err(reason) = check_new(&option, &wanted) {
                self.notice = Some(reason);
                return;
            }
            wanted.push(option);
        }
        self.wanted = wanted;
        self.input.clear();
    }

    fn replace(&mut self, options: Vec<String>) {
        self.wanted = options;
        self.removed.clear();
    }

    fn restore(&mut self, options: Vec<String>) {
        if let Err(reason) = check_list(&self.saved(), &options) {
            self.notice = Some(reason);
        } else if options == self.saved() {
            self.notice = Some("That backup matches the saved options.".into());
        } else {
            self.activity = Activity::Reviewing(Review::Restore(options));
        }
    }

    fn finish(&mut self, outcome: Outcome) {
        self.activity = Activity::Idle;
        self.notice = Some(match outcome.result {
            Ok(()) => {
                self.reload();
                "Saved. Restart to use the new options.".into()
            }
            // Pending changes are kept, so they can be tried again.
            Err(reason) => {
                // Unless the saved options are not the old ones, then they are out of date.
                self.reload_offered = outcome.saved != Saved::Unchanged;
                reason
            }
        });
        self.log = outcome.log;
    }
}
