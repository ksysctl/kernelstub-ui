use crate::app::{Activity, Message, State};
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, text};

/// The header button. It is disabled while changes are pending.
pub fn reload(state: &State) -> Element<'_, Message> {
    let idle = !state.busy() && !state.changed();
    button::standard("Reload")
        .on_press_maybe(idle.then_some(Message::Reload))
        .into()
}

/// Shown while there are pending changes.
pub fn footer(state: &State) -> Option<Element<'_, Message>> {
    if !state.busy() && !state.changed() {
        return None;
    }
    let status = match state.activity {
        Activity::Applying => "Applying changes…",
        Activity::Deleting => "Deleting backups…",
        Activity::Loading => "Loading…",
        Activity::CheckingBackups => "Checking backups…",
        _ => "Changes not applied yet",
    };
    let spacing = cosmic::theme::spacing();
    let press = |message| (!state.busy()).then_some(message);
    let row = widget::row::with_capacity(3)
        .push(text::body(status).width(Length::Fill))
        .push(button::standard("Discard").on_press_maybe(press(Message::Discard)))
        .push(button::suggested("Review changes").on_press_maybe(press(Message::Review)))
        .spacing(spacing.space_xxs)
        .align_y(Alignment::Center);
    Some(widget::container(row).padding(spacing.space_s).into())
}
