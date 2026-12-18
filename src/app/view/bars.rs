use crate::app::{Message, State};
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, text};

/// The header button. It is disabled while changes are pending.
pub fn reload(state: &State) -> Element<'_, Message> {
    let idle = !state.applying && !state.changed();
    button::standard("Reload")
        .on_press_maybe(idle.then_some(Message::Reload))
        .into()
}

/// Shown while there are pending changes.
pub fn footer(state: &State) -> Option<Element<'_, Message>> {
    if !state.applying && !state.changed() {
        return None;
    }
    let status = if state.applying {
        "Applying changes…"
    } else {
        "Changes not applied yet"
    };
    let press = |message| (!state.applying).then_some(message);
    let row = widget::row::with_capacity(3)
        .push(text::body(status).width(Length::Fill))
        .push(button::standard("Discard").on_press_maybe(press(Message::Discard)))
        .push(button::suggested("Review changes").on_press_maybe(press(Message::Review)))
        .spacing(8)
        .align_y(Alignment::Center);
    Some(widget::container(row).padding(16).into())
}
