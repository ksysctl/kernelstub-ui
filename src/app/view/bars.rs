use crate::app::{Activity, Message, State};
use crate::fl;
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, text};

/// The header button. It is disabled while changes are pending.
pub fn reload(state: &State) -> Element<'_, Message> {
    let idle = !state.busy() && !state.changed();
    button::standard(fl!("button-reload"))
        .on_press_maybe(idle.then_some(Message::Reload))
        .into()
}

/// Shown while there are pending changes.
pub fn footer(state: &State) -> Option<Element<'_, Message>> {
    if !state.busy() && !state.changed() {
        return None;
    }
    let status = match state.activity {
        Activity::Applying => fl!("status-applying"),
        Activity::Deleting => fl!("status-deleting"),
        Activity::Loading => fl!("loading"),
        Activity::CheckingBackups => fl!("status-checking"),
        _ => fl!("status-pending"),
    };
    let spacing = cosmic::theme::spacing();
    let press = |message| (!state.busy()).then_some(message);
    let row = widget::row::with_capacity(3)
        .push(text::body(status).width(Length::Fill))
        .push(button::standard(fl!("button-discard")).on_press_maybe(press(Message::Discard)))
        .push(button::suggested(fl!("button-review")).on_press_maybe(press(Message::Review)))
        .spacing(spacing.space_xxs)
        .align_y(Alignment::Center);
    Some(widget::container(row).padding(spacing.space_s).into())
}
