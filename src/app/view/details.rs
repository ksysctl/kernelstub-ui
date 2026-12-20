use crate::app::{Message, State};
use crate::apply::Kernelstub;
use cosmic::Element;
use cosmic::iced::widget::text::LineHeight;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, text};

const COLLAPSED_HEIGHT: f32 = 100.;
const EXPANDED_HEIGHT: f32 = 300.;

/// What applying the pending changes will do.
pub fn plan(state: &State) -> Element<'_, Message> {
    let wanted = state.reviewed().unwrap_or(&state.wanted);
    let steps = match Kernelstub::system() {
        Ok(kernelstub) => kernelstub.plan(&state.saved(), wanted),
        Err(reason) => vec![reason],
    };
    expandable(state, steps.join("\n"))
}

/// What kernelstub printed during the last change.
pub fn log(state: &State) -> Element<'_, Message> {
    expandable(state, state.log.trim().to_owned())
}

/// A checkbox that shows or hides `details`, and a button to resize their box.
fn expandable(state: &State, details: String) -> Element<'_, Message> {
    let (label, height) = if state.expand_details {
        ("Collapse", EXPANDED_HEIGHT)
    } else {
        ("Expand", COLLAPSED_HEIGHT)
    };
    let resize = button::text(label).on_press(Message::ExpandDetails(!state.expand_details));
    let header = widget::row::with_capacity(2)
        .push(
            widget::container(
                widget::checkbox(state.show_details)
                    .label("Show details")
                    .on_toggle(Message::ShowDetails),
            )
            .width(Length::Fill),
        )
        .push_maybe(state.show_details.then_some(resize))
        .align_y(Alignment::Center);

    widget::column::with_capacity(2)
        .push(header)
        .push_maybe(state.show_details.then(|| scroll_box(details, height)))
        .spacing(8)
        .into()
}

/// Small text that scrolls when it is taller than `max_height`.
fn scroll_box<'a>(details: String, max_height: f32) -> Element<'a, Message> {
    let text = text::monotext(details)
        .size(10)
        .line_height(LineHeight::Absolute(14.into()))
        .width(Length::Fill);
    // The padding keeps the text clear of the scroll bar.
    let content = widget::container(text).padding([8, 16, 8, 8]);
    widget::container(widget::scrollable(content).width(Length::Fill))
        .class(cosmic::theme::Container::Card)
        .width(Length::Fill)
        .max_height(max_height)
        .into()
}
