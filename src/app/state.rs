use super::Message;
use crate::apply::{Backup, Kernelstub, Outcome};
use crate::boot::{BootOptions, split};
use crate::edit::{check_new, put_back};

/// What the window shows, without any drawing.
#[derive(Debug)]
pub struct State {
    pub boot: Result<BootOptions, String>,
    pub backups: Vec<Backup>,
    /// The saved options with the user's pending changes.
    pub wanted: Vec<String>,
    pub input: String,
    pub notice: Option<String>,
    /// What kernelstub printed during the last change.
    pub log: String,
    pub show_details: bool,
    /// Whether the details box is tall.
    pub expand_details: bool,
    pub reviewing: bool,
    pub applying: bool,
    /// Names of the backups to delete once confirmed.
    pub deleting: Vec<String>,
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
            input: String::new(),
            notice: None,
            log: String::new(),
            show_details: false,
            expand_details: false,
            reviewing: false,
            applying: false,
            deleting: Vec::new(),
        };
        state.wanted = state.saved();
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

    pub fn update(&mut self, message: Message) -> Option<Request> {
        // Nothing may change while kernelstub is running.
        if self.applying && !matches!(message, Message::Applied(_) | Message::Deleted(_)) {
            return None;
        }
        if !matches!(message, Message::ShowDetails(_) | Message::ExpandDetails(_)) {
            self.notice = None;
        }
        match message {
            Message::Reload | Message::Discard => self.reload(),
            Message::Input(input) => self.input = input,
            Message::Add => self.add_input(),
            Message::Remove(option) => self.wanted.retain(|o| *o != option),
            Message::PutBack(option) => {
                self.wanted = put_back(&option, &self.saved(), &self.wanted);
            }
            Message::Restore(options) => self.restore(options),
            Message::ShowDetails(show) => self.show_details = show,
            Message::ExpandDetails(expand) => self.expand_details = expand,
            Message::Review => self.reviewing = true,
            Message::Cancel => {
                self.reviewing = false;
                self.deleting.clear();
            }
            Message::Apply => {
                self.reviewing = false;
                self.applying = true;
                return Some(Request::Apply {
                    saved: self.saved(),
                    wanted: self.wanted.clone(),
                });
            }
            Message::Applied(outcome) => self.finish(outcome),
            Message::Delete(names) => self.deleting = names,
            Message::ConfirmDelete => {
                return Some(Request::DeleteBackups(std::mem::take(&mut self.deleting)));
            }
            Message::Deleted(Ok(backups)) => self.backups = backups,
            Message::Deleted(Err(reason)) => self.notice = Some(reason),
        }
        None
    }

    /// Keeps what is being typed and how details are shown.
    fn reload(&mut self) {
        let input = std::mem::take(&mut self.input);
        *self = Self {
            input,
            show_details: self.show_details,
            expand_details: self.expand_details,
            ..Self::load()
        };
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

    fn restore(&mut self, options: Vec<String>) {
        self.wanted = options;
        self.reviewing = self.changed();
        if !self.reviewing {
            self.notice = Some("That backup matches the saved options.".into());
        }
    }

    fn finish(&mut self, outcome: Outcome) {
        self.applying = false;
        self.notice = Some(match outcome.result {
            Ok(()) => {
                self.reload();
                "Saved. Restart to use the new options.".into()
            }
            // Pending changes are kept, so they can be tried again.
            Err(reason) => reason,
        });
        self.log = outcome.log;
    }
}
