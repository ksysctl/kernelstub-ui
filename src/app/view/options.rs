use crate::app::{Message, State};
use crate::boot::BootOptions;
use crate::describe::describe;
use cosmic::Element;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, settings, text};

/// The saved options with their pending changes, and a field to add more.
pub fn editable<'a>(state: &'a State, boot: &'a BootOptions) -> Element<'a, Message> {
    let mut configured = settings::section().title("Your options");
    for c in &boot.configured {
        let (status, label, message) = if !state.wanted.contains(&c.option) {
            (
                "Will be removed",
                "Undo",
                Message::PutBack(c.option.clone()),
            )
        } else if c.active {
            ("Active", "Remove", Message::Remove(c.option.clone()))
        } else {
            ("After restart", "Remove", Message::Remove(c.option.clone()))
        };
        configured = configured.add(row(&c.option, status, Some((label, message))));
    }
    for option in &state.wanted {
        if !boot.configured.iter().any(|c| c.option == *option) {
            let undo = ("Undo", Message::Remove(option.clone()));
            configured = configured.add(row(option, "Will be added", Some(undo)));
        }
    }
    configured.add(add_field(&state.input)).into()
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
    option: &'a str,
    status: &'a str,
    action: Option<(&'a str, Message)>,
) -> Element<'a, Message> {
    let control = widget::row::with_capacity(2)
        .push(text::caption(status))
        .push_maybe(action.map(|(label, message)| button::standard(label).on_press(message)))
        .spacing(12)
        .align_y(Alignment::Center);
    settings::item::builder(option)
        .description(describe(option).unwrap_or("No description available"))
        .control(control)
        .into()
}
