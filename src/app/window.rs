use super::{Message, Request, State, view};
use crate::apply::{Backups, Kernelstub, Outcome};
use crate::boot::BootOptions;
use crate::{fl, localize};
use cosmic::app::{Core, Settings, Task};
use cosmic::iced::{Event, Size, Subscription, event, mouse, touch, window};
use cosmic::{Application, ApplicationExt, Element, executor};

const WINDOW: Size = Size::new(720., 640.);

/// Opens the window and returns once it is closed.
pub fn run() -> cosmic::iced::Result {
    localize::desktop();
    cosmic::app::run::<App>(Settings::default().size(WINDOW), ())
}

struct App {
    core: Core,
    state: State,
    /// Height of the window, to keep the review dialog inside it.
    height: f32,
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
            state: State::loading(),
            height: WINDOW.height,
        };
        let title = fl!("window-title");
        app.set_header_title(title.clone());
        let title = match app.core.main_window_id() {
            Some(id) => app.set_window_title(title, id),
            None => Task::none(),
        };
        (app, Task::batch([title, start(Request::Load)]))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        let moved = self.state.accepted_move(&message);
        let was_open = self.state.dialog_open();
        let work = self.state.update(message).map_or_else(Task::none, start);
        // The window behind a dialog keeps the keyboard, so the dialog takes the focus.
        if self.state.dialog_opened(was_open) {
            return Task::batch([work, cosmic::widget::button::focus(view::cancel_id())]);
        }
        // Keeps focus on the option that moved, as its row is now somewhere else.
        let Some((from, to)) = moved else {
            return work;
        };
        let id = view::moved_id(to < from, to, self.state.wanted.len());
        Task::batch([work, cosmic::widget::button::focus(id)])
    }

    /// Escape closes the open dialog like Cancel.
    fn on_escape(&mut self) -> Task<Message> {
        if self.state.dialog_open() {
            self.state.update(Message::Cancel);
        }
        Task::none()
    }

    /// While dragging, a release anywhere drops the option.
    fn subscription(&self) -> Subscription<Message> {
        if self.state.dragging.is_none() {
            return Subscription::none();
        }
        event::listen_with(|event, _, _| {
            matches!(
                event,
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
                    | Event::Touch(
                        touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }
                    )
            )
            .then_some(Message::Drop)
        })
    }

    fn header_end(&self) -> Vec<Element<'_, Message>> {
        vec![view::reload(&self.state)]
    }

    fn footer(&self) -> Option<Element<'_, Message>> {
        view::footer(&self.state)
    }

    fn on_window_resize(&mut self, _: window::Id, _: f32, height: f32) {
        self.height = height;
    }

    fn dialog(&self) -> Option<Element<'_, Message>> {
        view::review(&self.state, self.height).or_else(|| view::delete(&self.state, self.height))
    }

    fn view(&self) -> Element<'_, Message> {
        view::page(&self.state)
    }
}

/// Does the work without blocking the window.
fn start(request: Request) -> Task<Message> {
    cosmic::task::future(async move {
        match request {
            Request::Apply { saved, wanted } => {
                let outcome = in_background(move |k| Ok(k.apply(&saved, &wanted))).await;
                Message::Applied(outcome.unwrap_or_else(Outcome::stopped))
            }
            Request::DeleteBackups(names) => {
                match in_background(move |k| Ok(k.delete_backups(&names))).await {
                    Ok((backups, result)) => Message::Deleted(Some(backups), result),
                    Err(reason) => Message::Deleted(None, Err(reason)),
                }
            }
            Request::CheckBackups(names) => {
                Message::Checked(in_background(move |k| Ok(k.check_backups(&names))).await)
            }
            Request::Load => {
                let boot =
                    tokio::task::spawn_blocking(|| BootOptions::load().map_err(|e| e.to_string()))
                        .await
                        .unwrap_or_else(|e| Err(e.to_string()));
                let backups = in_background(|k| Ok(k.backups()))
                    .await
                    .unwrap_or_else(|reason| Backups {
                        problem: Some(reason),
                        ..Backups::default()
                    });
                Message::Loaded(boot, backups)
            }
        }
    })
}

async fn in_background<T: Send + 'static>(
    work: impl FnOnce(Kernelstub) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tokio::task::spawn_blocking(|| Kernelstub::system().and_then(work))
        .await
        .unwrap_or_else(|e| Err(e.to_string()))
}
