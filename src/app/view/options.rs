use super::item::item;
use crate::app::{Message, State};
use crate::boot::{BootOptions, is_system};
use crate::describe::describe;
use crate::edit::rows;
use cosmic::Element;
use cosmic::iced::mouse::Interaction;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, Id, button, icon, settings, text};
use std::borrow::Cow;

/// The options in order, including removed ones, and a field to add more.
pub fn editable<'a>(state: &'a State, boot: &'a BootOptions) -> Element<'a, Message> {
    let busy = state.busy();
    let mut section = settings::section().title("Your options");
    for r in rows(&state.saved(), &state.wanted, &state.removed) {
        let Some(position) = r.wanted else {
            let undo = Message::PutBack(r.saved.unwrap_or_default());
            let undo = ("Undo", (!busy).then_some(undo));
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
        let remove = (label, (!busy).then_some(Message::Remove(position)));
        let option = r.option.clone();
        let row = row(r.option, status, Some(remove));
        let moves = Moves {
            option,
            position,
            count: state.wanted.len(),
            // The button that had the focus before a dialog opened still gets key presses.
            busy: busy || state.dialog_open(),
        };
        section = section.add(draggable(row, moves, state.dragging.is_some()));
    }
    section.add(add_field(&state.input, busy)).into()
}

/// Where an option is in the list, to move it with buttons.
struct Moves {
    option: String,
    position: usize,
    count: usize,
    busy: bool,
}

/// The button that moves the option at this position up or down.
/// Focus follows a moved option by looking for the button at its new position.
pub fn move_id(up: bool, position: usize) -> Id {
    Id::new(format!(
        "move-{}-{position}",
        if up { "up" } else { "down" }
    ))
}

/// The button to focus after an option moved to `position` of `count`: the one that moved it,
/// or the other one if that cannot move any further.
pub fn moved_id(up: bool, position: usize, count: usize) -> Id {
    let blocked = if up {
        position == 0
    } else {
        position + 1 == count
    };
    move_id(up != blocked, position)
}

/// A button to move the option up or down, named after the option and its position.
fn mover(up: bool, moves: &Moves) -> Element<'static, Message> {
    let (bytes, label): (&[u8], _) = if up {
        (include_bytes!("../../../images/move-up.svg"), "up")
    } else {
        (include_bytes!("../../../images/move-down.svg"), "down")
    };
    let &Moves {
        ref option,
        position,
        count,
        busy,
    } = moves;
    let edge = if up { 0 } else { count - 1 };
    let message = if up {
        Message::MoveUp(position)
    } else {
        Message::MoveDown(position)
    };
    let icon = icon::from_svg_bytes(bytes).symbolic(true);
    button::icon(icon)
        .id(move_id(up, position))
        .padding(cosmic::theme::spacing().space_xxxs)
        .name(format!(
            "Move {option} {label}, position {} of {count}",
            position + 1
        ))
        .tooltip(format!("Move {label}"))
        .on_press_maybe((!busy && position != edge).then_some(message))
        .into()
}

/// Adds a handle to drag the row with and buttons to move it. Other rows make room as it
/// passes over a dragged one.
fn draggable<'a>(row: Element<'a, Message>, moves: Moves, dragging: bool) -> Element<'a, Message> {
    let Moves { position, busy, .. } = moves;
    let spacing = cosmic::theme::spacing();
    // Not every icon theme has a drag handle.
    let dots =
        icon::from_svg_bytes(include_bytes!("../../../images/drag-handle.svg")).symbolic(true);
    // Fixed, so the drag target does not shrink in compact density.
    let handle = widget::container(icon::icon(dots).size(16)).padding(8);
    // While busy the handle is only an image: no press and no grab cursor.
    let handle: Element<'_, Message> = if busy {
        handle.into()
    } else {
        widget::mouse_area(handle)
            .interaction(Interaction::Grab)
            .on_press(Message::Drag(position))
            .into()
    };
    // Stacked, so the row keeps its width in small windows.
    let movers = widget::column::with_capacity(2)
        .push(mover(true, &moves))
        .push(mover(false, &moves));
    let row = widget::row::with_capacity(3)
        .push(handle)
        .push(movers)
        .push(row)
        .spacing(spacing.space_xxs)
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

fn add_field(input: &str, busy: bool) -> Element<'_, Message> {
    let can_add = !busy && !input.trim().is_empty();
    let field = widget::text_input("Add an option, such as nomodeset", input).width(Length::Fill);
    // Without handlers the input is disabled.
    let field = if busy {
        field
    } else {
        field.on_input(Message::Input).on_submit(|_| Message::Add)
    };
    widget::row::with_capacity(2)
        .push(field)
        .push(button::standard("Add").on_press_maybe(can_add.then_some(Message::Add)))
        .spacing(cosmic::theme::spacing().space_xxs)
        .align_y(Alignment::Center)
        .into()
}

/// One option with its description, status and optional button.
pub fn row<'a>(
    option: impl Into<Cow<'a, str>>,
    status: &'a str,
    action: Option<(&'a str, Option<Message>)>,
) -> Element<'a, Message> {
    let option = option.into();
    let description = describe(&option).unwrap_or("No description available");
    let control = widget::row::with_capacity(2)
        .push(text::caption(status))
        .push_maybe(action.map(|(label, message)| button::standard(label).on_press_maybe(message)))
        .spacing(cosmic::theme::spacing().space_xs)
        .align_y(Alignment::Center);
    item(option, description, control)
}
