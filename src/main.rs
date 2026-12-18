//! A read-only window showing kernelstub's boot options.

use cosmic::app::{Core, Settings, Task};
use cosmic::iced::{Length, Size};
use cosmic::widget::{self, settings};
use cosmic::{Application, ApplicationExt, Element, executor};
use kernelstub_ui::{boot::BootOptions, describe::describe};

const TITLE: &str = "Boot Options";

fn main() -> cosmic::iced::Result {
    cosmic::app::run::<App>(Settings::default().size(Size::new(720., 640.)), ())
}

#[derive(Clone, Debug)]
enum Message {
    Reload,
}

struct App {
    core: Core,
    boot: Result<BootOptions, String>,
}

fn load() -> Result<BootOptions, String> {
    BootOptions::load().map_err(|e| e.to_string())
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
        let mut app = Self { core, boot: load() };
        app.set_header_title(TITLE.to_owned());
        let task = match app.core.main_window_id() {
            Some(id) => app.set_window_title(TITLE.to_owned(), id),
            None => Task::none(),
        };
        (app, task)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Reload => self.boot = load(),
        }
        Task::none()
    }

    fn header_end(&self) -> Vec<Element<'_, Message>> {
        vec![
            widget::button::standard("Reload")
                .on_press(Message::Reload)
                .into(),
        ]
    }

    fn view(&self) -> Element<'_, Message> {
        let sections = match &self.boot {
            Ok(boot) => sections(boot),
            Err(error) => vec![widget::text::body(error.as_str()).into()],
        };
        let content = widget::container(settings::view_column(sections))
            .max_width(800.)
            .padding(24);
        widget::scrollable(widget::container(content).center_x(Length::Fill))
            .height(Length::Fill)
            .into()
    }
}

fn sections(boot: &BootOptions) -> Vec<Element<'_, Message>> {
    let mut sections = Vec::new();
    if boot.restart_needed() {
        sections.push(
            widget::text::body("Some saved options are not in use yet. Restart to apply them.")
                .into(),
        );
    }

    let mut configured = settings::section().title("Your options");
    if boot.configured.is_empty() {
        configured = configured.add(widget::text::body("No options saved"));
    }
    for c in &boot.configured {
        let state = if c.active { "Active" } else { "After restart" };
        configured = configured.add(row(&c.option, state));
    }
    sections.push(configured.into());

    for (title, state, options) in [
        ("Active but not saved", "This session only", &boot.unsaved),
        ("Managed by the system", "", &boot.system),
    ] {
        if !options.is_empty() {
            let section = settings::section().title(title);
            sections.push(section.extend(options.iter().map(|o| row(o, state))).into());
        }
    }
    sections
}

fn row<'a>(option: &'a str, state: &'a str) -> Element<'a, Message> {
    settings::item::builder(option)
        .description(describe(option).unwrap_or("No description available"))
        .control(widget::text::caption(state))
        .into()
}
