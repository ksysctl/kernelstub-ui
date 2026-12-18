use super::Message;
use crate::apply::{Backup, Kernelstub};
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
    pub reviewing: bool,
    pub applying: bool,
}

/// A change for kernelstub to make in the background.
#[derive(Debug, PartialEq, Eq)]
pub struct Request {
    pub saved: Vec<String>,
    pub wanted: Vec<String>,
}

impl State {
    pub fn new(boot: Result<BootOptions, String>, backups: Vec<Backup>) -> Self {
        let mut state = Self {
            boot,
            backups,
            wanted: Vec::new(),
            input: String::new(),
            notice: None,
            reviewing: false,
            applying: false,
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
        if self.applying && !matches!(message, Message::Applied(_)) {
            return None;
        }
        self.notice = None;
        match message {
            Message::Reload | Message::Discard => self.reload(),
            Message::Input(input) => self.input = input,
            Message::Add => self.add_input(),
            Message::Remove(option) => self.wanted.retain(|o| *o != option),
            Message::PutBack(option) => {
                self.wanted = put_back(&option, &self.saved(), &self.wanted);
            }
            Message::Restore(options) => self.restore(options),
            Message::Review => self.reviewing = true,
            Message::Cancel => self.reviewing = false,
            Message::Apply => {
                self.reviewing = false;
                self.applying = true;
                return Some(Request {
                    saved: self.saved(),
                    wanted: self.wanted.clone(),
                });
            }
            Message::Applied(result) => self.finish(result),
        }
        None
    }

    /// Keeps what is being typed.
    fn reload(&mut self) {
        let input = std::mem::take(&mut self.input);
        *self = Self {
            input,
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

    fn finish(&mut self, result: Result<(), String>) {
        self.applying = false;
        self.notice = Some(match result {
            Ok(()) => {
                self.reload();
                "Saved. Restart to use the new options.".into()
            }
            // Pending changes are kept, so they can be tried again.
            Err(reason) => reason,
        });
    }
}
