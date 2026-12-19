use crate::app::{Message, State};
use crate::boot::{BootOptions, is_system};
use crate::describe::describe;
use crate::edit::rows;
use cosmic::Element;
use cosmic::iced::mouse::Interaction;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, icon, settings, text};
use std::borrow::Cow;

/// The options in order, including removed ones, and a field to add more.
pub fn editable<'a>(state: &'a State, boot: &'a BootOptions) -> Element<'a, Message> {
    let mut section = settings::section().title("Your options");
    for r in rows(&state.saved(), &state.wanted, &state.removed) {
        let Some(position) = r.wanted else {
            let undo = ("Undo", Message::PutBack(r.saved.unwrap_or_default()));
            section = section.add(row(r.option, "Will be removed", Some(undo)));
            continue;
        };
        if r.saved.is_some() && is_system(&r.option) {
            let row = row(r.option, "Managed by the system", None);
            section = section.add(drop_target(row, position, state.dragging.is_some()));
            continue;
        }
        let (status, label) = match r.saved.map(|i| &boot.configured[i]) {
            _ if state.dragging == Some(position) => ("Moving", "Remove"),
            Some(c) if c.active => ("Active", "Remove"),
            Some(_) => ("After restart", "Remove"),
            None => ("Will be added", "Undo"),
        };
        let remove = (label, Message::Remove(position));
        let row = row(r.option, status, Some(remove));
        section = section.add(draggable(row, position, state.dragging.is_some()));
    }
    section.add(add_field(&state.input)).into()
}

/// Adds a handle to drag the row with. Other rows make room as it passes over them.
fn draggable(row: Element<'_, Message>, position: usize, dragging: bool) -> Element<'_, Message> {
    // Not every icon theme has a drag handle.
    let dots =
        icon::from_svg_bytes(include_bytes!("../../../images/drag-handle.svg")).symbolic(true);
    let handle = widget::mouse_area(widget::container(icon::icon(dots).size(16)).padding(8))
        .interaction(Interaction::Grab)
        .on_press(Message::Drag(position));
    let row = widget::row::with_capacity(2)
        .push(handle)
        .push(row)
        .spacing(8)
        .align_y(Alignment::Center);
    drop_target(row.into(), position, dragging)
}

/// While dragging, lets the dragged option take this position.
fn drop_target(row: Element<'_, Message>, position: usize, dragging: bool) -> Element<'_, Message> {
    if dragging {
        widget::mouse_area(row)
            .interaction(Interaction::Grabbing)
            .on_enter(Message::DragOver(position))
            .into()
    } else {
        row
    }
}

fn add_field(input: &str) -> Element<'_, Message> {
    let can_add = !input.trim().is_empty();
    widget::row::with_capacity(2)
        .push(
            widget::text_input("Add an option, such as nomodeset", input)
                .on_input(Message::Input)
                .on_submit(|_| Message::Add)
                .width(Length::Fill),
        )
        .push(button::standard("Add").on_press_maybe(can_add.then_some(Message::Add)))
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
}

/// One option with its description, status and optional button.
pub fn row<'a>(
    option: impl Into<Cow<'a, str>>,
    status: &'a str,
    action: Option<(&'a str, Message)>,
) -> Element<'a, Message> {
    let option = option.into();
    let description = describe(&option).unwrap_or("No description available");
    let control = widget::row::with_capacity(2)
        .push(text::caption(status))
        .push_maybe(action.map(|(label, message)| button::standard(label).on_press(message)))
        .spacing(12)
        .align_y(Alignment::Center);
    settings::item::builder(option)
        .description(description)
        .control(control)
        .into()
}
