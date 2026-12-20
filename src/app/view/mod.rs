//! Draws the state. Nothing here changes it.

mod backups;
mod bars;
mod details;
mod dialog;
mod item;
mod options;
mod review;
mod sections;
mod suggestions;

pub use backups::delete;
pub use bars::{footer, reload};
pub use dialog::cancel_id;
pub use options::moved_id;
pub use review::review;

use super::{Message, State};
use crate::VERSION;
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, settings, text};

/// The main content.
pub fn page(state: &State) -> Element<'_, Message> {
    let spacing = cosmic::theme::spacing();
    let mut sections: Vec<Element<'_, Message>> = Vec::new();
    if state.notice.is_some() || state.reload_offered {
        let mut row = widget::row::with_capacity(2)
            .push(text::heading(state.notice.as_deref().unwrap_or_default()).width(Length::Fill))
            .spacing(spacing.space_xxs)
            .align_y(Alignment::Center);
        if state.reload_offered {
            row = row.push(
                button::standard("Reload")
                    .on_press_maybe((!state.busy()).then_some(Message::Reload)),
            );
        }
        sections.push(row.into());
    }
    if !state.log.is_empty() {
        sections.push(details::log(state));
    }
    if let Some(problem) = &state.backups.problem {
        sections.push(text::body(format!("Backups: {problem}")).into());
    }
    match &state.boot {
        _ if !state.loaded => sections.push(text::body("Loading…").into()),
        Ok(boot) => sections.extend(sections::all(state, boot)),
        Err(error) => sections.push(text::body(error.as_str()).into()),
    }
    sections.push(text::caption(format!("Version {VERSION}")).into());
    let content = widget::container(settings::view_column(sections))
        .max_width(800.)
        .padding(spacing.space_m);
    widget::scrollable(widget::container(content).center_x(Length::Fill))
        .height(Length::Fill)
        .into()
}
