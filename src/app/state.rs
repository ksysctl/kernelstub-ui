use super::{Activity, Message, Review};
use crate::apply::{Backups, Outcome, Saved};
use crate::boot::{BootOptions, is_system, split};
use crate::edit::{Conflict, check_list, check_new, conflicts, put_back, rows};

/// What the window shows, without any drawing.
#[derive(Debug)]
pub struct State {
    pub boot: Result<BootOptions, String>,
    pub backups: Backups,
    /// Whether the options were read at least once.
    pub loaded: bool,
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
    /// Reads the options and the backups.
    Load,
    /// Checks that the older backups can be read.
    CheckBackups(Vec<String>),
}

impl State {
    pub fn new(boot: Result<BootOptions, String>, backups: Backups) -> Self {
        let mut state = Self {
            boot,
            backups,
            loaded: true,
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

    /// Nothing is read yet: the window shows that it is loading until `Message::Loaded`.
    pub fn loading() -> Self {
        Self {
            loaded: false,
            activity: Activity::Loading,
            ..Self::new(Ok(BootOptions::default()), Backups::default())
        }
    }

    pub fn saved(&self) -> Vec<String> {
        self.boot.as_ref().map_or_else(
            |_| Vec::new(),
            |boot| boot.configured.iter().map(|c| c.option.clone()).collect(),
        )
    }

    pub fn changed(&self) -> bool {
        self.boot.as_ref().map_or(!self.wanted.is_empty(), |boot| {
            !boot.configured.iter().map(|c| &c.option).eq(&self.wanted)
        })
    }

    /// The options being reviewed: the pending changes or the backup to restore.
    pub fn reviewed(&self) -> Option<&[String]> {
        match &self.activity {
            Activity::Reviewing(Review::Draft) => Some(&self.wanted),
            Activity::Reviewing(Review::Restore(options)) => Some(options),
            _ => None,
        }
    }

    /// Whether work is running in the background. Nothing may change meanwhile.
    pub fn busy(&self) -> bool {
        matches!(
            self.activity,
            Activity::Applying | Activity::Deleting | Activity::Loading | Activity::CheckingBackups
        )
    }

    /// Whether a confirmation is open.
    pub fn dialog_open(&self) -> bool {
        matches!(
            self.activity,
            Activity::Reviewing(_) | Activity::ConfirmingDelete(_)
        )
    }

    /// Whether a dialog opened since `was_open`, so the focus has to go into it.
    pub fn dialog_opened(&self, was_open: bool) -> bool {
        !was_open && self.dialog_open()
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
                    | Message::Loaded(..)
                    | Message::Checked(..)
            )
        {
            return None;
        }
        // A completion only counts for the operation it belongs to.
        let stale = match message {
            Message::Applied(_) => self.activity != Activity::Applying,
            Message::Deleted(..) => self.activity != Activity::Deleting,
            Message::Loaded(..) => self.activity != Activity::Loading,
            Message::Checked(..) => self.activity != Activity::CheckingBackups,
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
                | Message::Loaded(..)
        ) {
            self.notice = None;
        }
        // Anything else ends a drag, as it may change the positions.
        let dragging = self.dragging.take();
        match message {
            Message::Reload | Message::Discard => return Some(self.start_loading()),
            Message::Input(input) => self.input = input,
            Message::Add => {
                if self.add_input() {
                    self.refresh_conflicts();
                }
            }
            Message::Remove(position) if self.is_managed(position) => {}
            Message::Remove(position) if position < self.wanted.len() => {
                let rows = rows(&self.saved(), &self.wanted, &self.removed);
                let saved = rows.iter().find(|r| r.wanted == Some(position));
                if let Some(saved) = saved.and_then(|r| r.saved) {
                    self.removed.push(saved);
                }
                self.wanted.remove(position);
                self.refresh_conflicts();
            }
            Message::Remove(_) => {}
            Message::PutBack(position) => {
                self.wanted = put_back(position, &self.saved(), &self.wanted, &self.removed);
                self.removed.retain(|&i| i != position);
                self.refresh_conflicts();
            }
            Message::Drag(position) if self.is_managed(position) => {}
            Message::Drag(position) => self.dragging = Some(position),
            Message::DragOver(position) => {
                if let Some(from) = dragging {
                    self.dragging = Some(if self.move_option(from, position) {
                        position
                    } else {
                        from
                    });
                }
            }
            Message::Drop => {}
            Message::MoveUp(_) | Message::MoveDown(_) => {
                if let Some((from, to)) = self.accepted_move(&message) {
                    self.move_option(from, to);
                    self.refresh_conflicts();
                }
            }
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
                    }
                    self.reload_offered = false;
                    return Some(Request::Apply {
                        saved: self.saved(),
                        wanted: self.wanted.clone(),
                    });
                }
                other => self.activity = other,
            },
            Message::Applied(outcome) => return self.finish(outcome),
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
            Message::DeleteOlder if !self.backups.older.is_empty() => {
                self.activity = Activity::CheckingBackups;
                return Some(Request::CheckBackups(self.backups.older.clone()));
            }
            Message::DeleteOlder => {}
            Message::Checked(Err(reason)) => {
                self.activity = Activity::Idle;
                self.notice = Some(reason);
            }
            Message::Checked(Ok((valid, skipped))) => {
                self.backups.older.retain(|name| !skipped.contains(name));
                self.backups.skipped.extend(skipped);
                if valid.is_empty() {
                    self.activity = Activity::Idle;
                    self.notice = Some(
                        "None of the older backups can be read, so none can be deleted.".into(),
                    );
                } else {
                    self.activity = Activity::ConfirmingDelete(valid);
                }
            }
            Message::Loaded(boot, backups) => {
                self.boot = boot;
                self.backups = backups;
                self.loaded = true;
                self.replace(self.saved());
                self.activity = Activity::Idle;
            }
        }
        // The conflicts wait for the end of a drag, so the rows do not jump meanwhile.
        if dragging.is_some() && self.dragging.is_none() {
            self.refresh_conflicts();
        }
        None
    }

    fn refresh_conflicts(&mut self) {
        self.conflicts = conflicts(&self.wanted);
    }

    /// Starts reading again. What is typed, how details are shown and the log of a
    /// failed change are kept. The window stays as it is, but disabled, until it is done.
    fn start_loading(&mut self) -> Request {
        if !self.reload_offered {
            self.log.clear();
        }
        self.reload_offered = false;
        self.activity = Activity::Loading;
        Request::Load
    }

    /// Whether the option at this position is a managed one that is already saved.
    pub fn is_managed(&self, position: usize) -> bool {
        let saved = self.saved();
        rows(&saved, &self.wanted, &self.removed)
            .iter()
            .any(|r| r.wanted == Some(position) && r.saved.is_some() && is_system(&r.option))
    }

    /// The positions a move message goes from and to, if it is accepted now.
    pub fn accepted_move(&self, message: &Message) -> Option<(usize, usize)> {
        let (from, to) = message.step()?;
        let inside = from < self.wanted.len() && to < self.wanted.len();
        (!self.busy() && !self.dialog_open() && inside && !self.is_managed(from))
            .then_some((from, to))
    }

    /// Moves an option to another position. Returns whether it did.
    fn move_option(&mut self, from: usize, to: usize) -> bool {
        let len = self.wanted.len();
        if from >= len || to >= len {
            return false;
        }
        let option = self.wanted.remove(from);
        self.wanted.insert(to, option);
        true
    }

    /// Whether the typed options were added.
    fn add_input(&mut self) -> bool {
        let mut wanted = self.wanted.clone();
        for option in split(&self.input) {
            if let Err(reason) = check_new(&option, &wanted) {
                self.notice = Some(reason);
                return false;
            }
            wanted.push(option);
        }
        self.wanted = wanted;
        self.input.clear();
        true
    }

    fn replace(&mut self, options: Vec<String>) {
        self.wanted = options;
        self.removed.clear();
        self.refresh_conflicts();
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

    fn finish(&mut self, outcome: Outcome) -> Option<Request> {
        self.activity = Activity::Idle;
        let request = match outcome.result {
            Ok(()) => {
                self.notice = Some("Saved. Restart to use the new options.".into());
                Some(self.start_loading())
            }
            // Pending changes are kept, so they can be tried again.
            Err(reason) => {
                self.notice = Some(reason);
                // Unless the saved options are not the old ones, then they are out of date.
                self.reload_offered = outcome.saved != Saved::Unchanged;
                None
            }
        };
        self.log = outcome.log;
        request
    }
}
