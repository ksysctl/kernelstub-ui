//! A window to view and change kernelstub's boot options.

use cosmic::app::{Core, Settings, Task};
use cosmic::iced::{Alignment, Length, Size};
use cosmic::widget::{self, button, settings, text};
use cosmic::{Application, ApplicationExt, Element, executor};
use kernelstub_ui::apply::{Backup, Kernelstub};
use kernelstub_ui::boot::{BootOptions, split};
use kernelstub_ui::describe::describe;
use kernelstub_ui::edit::{Changes, check_new, put_back};

const TITLE: &str = "Boot Options";
const SHOWN_BACKUPS: usize = 5;

fn main() -> cosmic::iced::Result {
    cosmic::app::run::<App>(Settings::default().size(Size::new(720., 640.)), ())
}

#[derive(Clone, Debug)]
enum Message {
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
    Applied(Result<(), String>),
}

struct App {
    core: Core,
    boot: Result<BootOptions, String>,
    backups: Vec<Backup>,
    /// The saved options with the user's pending changes.
    wanted: Vec<String>,
    input: String,
    notice: Option<String>,
    reviewing: bool,
    applying: bool,
}

impl App {
    fn load(&mut self) {
        self.boot = BootOptions::load().map_err(|e| e.to_string());
        self.backups = Kernelstub::system()
            .map(|k| k.backups())
            .unwrap_or_default();
        self.wanted = self.saved();
    }

    fn saved(&self) -> Vec<String> {
        self.boot.as_ref().map_or_else(
            |_| Vec::new(),
            |boot| boot.configured.iter().map(|c| c.option.clone()).collect(),
        )
    }

    fn changed(&self) -> bool {
        self.wanted != self.saved()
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
}

impl Application for App {
    type Executor = executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "io.github.ksysctl.KernelstubUi";

    fn core(&self) -> &Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut Core {
        &mut self.core
    }

    fn init(core: Core, (): ()) -> (Self, Task<Message>) {
        let mut app = Self {
            core,
            boot: Ok(BootOptions::default()),
            backups: Vec::new(),
            wanted: Vec::new(),
            input: String::new(),
            notice: None,
            reviewing: false,
            applying: false,
        };
        app.load();
        app.set_header_title(TITLE.to_owned());
        let task = match app.core.main_window_id() {
            Some(id) => app.set_window_title(TITLE.to_owned(), id),
            None => Task::none(),
        };
        (app, task)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // Nothing may change while kernelstub is running.
        if self.applying && !matches!(message, Message::Applied(_)) {
            return Task::none();
        }
        self.notice = None;
        match message {
            Message::Reload | Message::Discard => self.load(),
            Message::Input(input) => self.input = input,
            Message::Add => self.add_input(),
            Message::Remove(option) => self.wanted.retain(|o| *o != option),
            Message::PutBack(option) => {
                self.wanted = put_back(&option, &self.saved(), &self.wanted);
            }
            Message::Restore(options) => {
                self.wanted = options;
                self.reviewing = self.changed();
                if !self.reviewing {
                    self.notice = Some("That backup matches the saved options.".into());
                }
            }
            Message::Review => self.reviewing = true,
            Message::Cancel => self.reviewing = false,
            Message::Apply => {
                self.reviewing = false;
                self.applying = true;
                let (saved, wanted) = (self.saved(), self.wanted.clone());
                return cosmic::task::future(async move {
                    let job = tokio::task::spawn_blocking(move || {
                        Kernelstub::system()?.apply(&saved, &wanted)
                    });
                    Message::Applied(job.await.unwrap_or_else(|e| Err(e.to_string())))
                });
            }
            Message::Applied(result) => {
                self.applying = false;
                self.notice = Some(match result {
                    Ok(()) => {
                        self.load();
                        "Saved. Restart to use the new options.".into()
                    }
                    // Pending changes are kept, so they can be tried again.
                    Err(reason) => reason,
                });
            }
        }
        Task::none()
    }

    fn header_end(&self) -> Vec<Element<'_, Message>> {
        let idle = !self.applying && !self.changed();
        vec![
            button::standard("Reload")
                .on_press_maybe(idle.then_some(Message::Reload))
                .into(),
        ]
    }

    fn footer(&self) -> Option<Element<'_, Message>> {
        if !self.applying && !self.changed() {
            return None;
        }
        let status = if self.applying {
            "Applying changes…"
        } else {
            "Changes not applied yet"
        };
        let press = |message| (!self.applying).then_some(message);
        let row = widget::row::with_capacity(3)
            .push(text::body(status).width(Length::Fill))
            .push(button::standard("Discard").on_press_maybe(press(Message::Discard)))
            .push(button::suggested("Review changes").on_press_maybe(press(Message::Review)))
            .spacing(8)
            .align_y(Alignment::Center);
        Some(widget::container(row).padding(16).into())
    }

    fn dialog(&self) -> Option<Element<'_, Message>> {
        if !self.reviewing {
            return None;
        }
        let changes = Changes::between(&self.saved(), &self.wanted);
        let mut lines = Vec::new();
        lines.extend(changes.added.iter().map(|o| format!("Add: {o}")));
        lines.extend(changes.removed.iter().map(|o| format!("Remove: {o}")));
        lines.extend(changes.warnings.iter().map(|w| format!("Warning: {w}")));
        lines.push(if self.wanted.is_empty() {
            "Result: no options".into()
        } else {
            format!("Result: {}", self.wanted.join(" "))
        });
        let lines: Vec<_> = lines
            .into_iter()
            .map(|line| Element::from(text::body(line)))
            .collect();

        Some(
            widget::dialog()
                .title("Apply these changes?")
                .body(
                    "A wrong option can stop the computer from starting. \
                     The current options are backed up first.",
                )
                .control(widget::column::with_children(lines).spacing(8))
                .primary_action(button::suggested("Apply").on_press(Message::Apply))
                .secondary_action(button::standard("Cancel").on_press(Message::Cancel))
                .into(),
        )
    }

    fn view(&self) -> Element<'_, Message> {
        let mut sections: Vec<Element<'_, Message>> = Vec::new();
        if let Some(notice) = &self.notice {
            sections.push(text::heading(notice.as_str()).into());
        }
        match &self.boot {
            Ok(boot) => sections.extend(self.sections(boot)),
            Err(error) => sections.push(text::body(error.as_str()).into()),
        }
        let content = widget::container(settings::view_column(sections))
            .max_width(800.)
            .padding(24);
        widget::scrollable(widget::container(content).center_x(Length::Fill))
            .height(Length::Fill)
            .into()
    }
}

impl App {
    fn sections<'a>(&'a self, boot: &'a BootOptions) -> Vec<Element<'a, Message>> {
        let mut sections = Vec::new();
        if boot.restart_needed() {
            sections.push(
                text::body("Some saved options are not in use yet. Restart to apply them.").into(),
            );
        }

        let mut configured = settings::section().title("Your options");
        for c in &boot.configured {
            let (state, label, message) = if !self.wanted.contains(&c.option) {
                (
                    "Will be removed",
                    "Undo",
                    Message::PutBack(c.option.clone()),
                )
            } else if c.active {
                ("Active", "Remove", Message::Remove(c.option.clone()))
            } else {
                ("After restart", "Remove", Message::Remove(c.option.clone()))
            };
            configured = configured.add(row(&c.option, state, Some((label, message))));
        }
        for option in &self.wanted {
            if !boot.configured.iter().any(|c| c.option == *option) {
                let undo = ("Undo", Message::Remove(option.clone()));
                configured = configured.add(row(option, "Will be added", Some(undo)));
            }
        }
        let can_add = !self.input.trim().is_empty();
        let add = widget::row::with_capacity(2)
            .push(
                widget::text_input("Add an option, such as nomodeset", &self.input)
                    .on_input(Message::Input)
                    .on_submit(|_| Message::Add)
                    .width(Length::Fill),
            )
            .push(button::standard("Add").on_press_maybe(can_add.then_some(Message::Add)))
            .spacing(8)
            .align_y(Alignment::Center);
        sections.push(configured.add(add).into());

        for (title, state, options) in [
            ("Active but not saved", "This session only", &boot.unsaved),
            ("Managed by the system", "", &boot.system),
        ] {
            if !options.is_empty() {
                let rows = options.iter().map(|option| row(option, state, None));
                sections.push(settings::section().title(title).extend(rows).into());
            }
        }

        if !self.backups.is_empty() {
            let rows = self.backups.iter().take(SHOWN_BACKUPS).map(|backup| {
                let restore =
                    button::standard("Restore").on_press(Message::Restore(backup.options.clone()));
                Element::from(
                    settings::item::builder(backup.name.as_str())
                        .description(backup.options.join(" "))
                        .control(restore),
                )
            });
            sections.push(settings::section().title("Backups").extend(rows).into());
        }
        sections
    }
}

fn row<'a>(
    option: &'a str,
    state: &'a str,
    action: Option<(&'a str, Message)>,
) -> Element<'a, Message> {
    let control = widget::row::with_capacity(2)
        .push(text::caption(state))
        .push_maybe(action.map(|(label, message)| button::standard(label).on_press(message)))
        .spacing(12)
        .align_y(Alignment::Center);
    settings::item::builder(option)
        .description(describe(option).unwrap_or("No description available"))
        .control(control)
        .into()
}
