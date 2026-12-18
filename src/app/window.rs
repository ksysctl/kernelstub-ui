use super::{Message, Request, State, view};
use crate::apply::Kernelstub;
use cosmic::app::{Core, Settings, Task};
use cosmic::iced::Size;
use cosmic::{Application, ApplicationExt, Element, executor};

const TITLE: &str = "Boot Options";

/// Opens the window and returns once it is closed.
pub fn run() -> cosmic::iced::Result {
    cosmic::app::run::<App>(Settings::default().size(Size::new(720., 640.)), ())
}

struct App {
    core: Core,
    state: State,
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
            state: State::load(),
        };
        app.set_header_title(TITLE.to_owned());
        let task = match app.core.main_window_id() {
            Some(id) => app.set_window_title(TITLE.to_owned(), id),
            None => Task::none(),
        };
        (app, task)
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        self.state.update(message).map_or_else(Task::none, apply)
    }

    fn header_end(&self) -> Vec<Element<'_, Message>> {
        vec![view::reload(&self.state)]
    }

    fn footer(&self) -> Option<Element<'_, Message>> {
        view::footer(&self.state)
    }

    fn dialog(&self) -> Option<Element<'_, Message>> {
        view::review(&self.state)
    }

    fn view(&self) -> Element<'_, Message> {
        view::page(&self.state)
    }
}

/// Runs kernelstub without blocking the window.
fn apply(request: Request) -> Task<Message> {
    cosmic::task::future(async move {
        let job = tokio::task::spawn_blocking(move || {
            Kernelstub::system()?.apply(&request.saved, &request.wanted)
        });
        Message::Applied(job.await.unwrap_or_else(|e| Err(e.to_string())))
    })
}
