//! Draws the state. Nothing here changes it.

mod bars;
mod options;
mod review;
mod sections;

pub use bars::{footer, reload};
pub use review::review;

use super::{Message, State};
use cosmic::Element;
use cosmic::iced::Length;
use cosmic::widget::{self, settings, text};

/// The main content.
pub fn page(state: &State) -> Element<'_, Message> {
    let mut sections: Vec<Element<'_, Message>> = Vec::new();
    if let Some(notice) = &state.notice {
        sections.push(text::heading(notice.as_str()).into());
    }
    match &state.boot {
        Ok(boot) => sections.extend(sections::all(state, boot)),
        Err(error) => sections.push(text::body(error.as_str()).into()),
    }
    let content = widget::container(settings::view_column(sections))
        .max_width(800.)
        .padding(24);
    widget::scrollable(widget::container(content).center_x(Length::Fill))
        .height(Length::Fill)
        .into()
}
