use crate::app::{Message, State};
use crate::apply::Kernelstub;
use crate::fl;
use cosmic::Element;
use cosmic::iced::widget::text::{LineHeight, Wrapping};
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, button, text};

const COLLAPSED_HEIGHT: f32 = 100.;
const EXPANDED_HEIGHT: f32 = 300.;

/// What applying the pending changes will do. It does not scroll by itself, as the review does.
pub fn plan(state: &State) -> Element<'_, Message> {
    expandable(
        state,
        || {
            let wanted = state.reviewed().unwrap_or(&state.wanted);
            let steps = match Kernelstub::system() {
                Ok(kernelstub) => kernelstub.plan(&state.saved(), wanted),
                Err(reason) => vec![reason],
            };
            steps.join("\n")
        },
        false,
    )
}

/// What kernelstub printed during the last change.
pub fn log(state: &State) -> Element<'_, Message> {
    expandable(state, || state.log.trim().to_owned(), true)
}

/// A checkbox that shows or hides `details`, and a button to resize their box if it `scrolls`.
/// The details are only made when shown.
fn expandable(
    state: &State,
    details: impl FnOnce() -> String,
    scrolls: bool,
) -> Element<'_, Message> {
    let (label, height) = if state.expand_details {
        (fl!("button-collapse"), EXPANDED_HEIGHT)
    } else {
        (fl!("button-expand"), COLLAPSED_HEIGHT)
    };
    let resize = button::text(label).on_press(Message::ExpandDetails(!state.expand_details));
    let header = widget::row::with_capacity(2)
        .push(
            widget::container(
                widget::checkbox(state.show_details)
                    .label(fl!("show-details"))
                    .on_toggle(Message::ShowDetails),
            )
            .width(Length::Fill),
        )
        .push_maybe((state.show_details && scrolls).then_some(resize))
        .align_y(Alignment::Center);

    widget::column::with_capacity(2)
        .push(header)
        .push_maybe(
            state
                .show_details
                .then(|| scroll_box(details(), height, scrolls)),
        )
        .spacing(cosmic::theme::spacing().space_xxs)
        .into()
}

/// Small text that scrolls when it is taller than `max_height`, or all of it if not `scrolls`.
fn scroll_box<'a>(details: String, max_height: f32, scrolls: bool) -> Element<'a, Message> {
    let space = cosmic::theme::spacing();
    // As tall as the text at any size: monotext pins its line height to 20 px.
    let text = text::monotext(details)
        .line_height(LineHeight::Relative(20. / 14.))
        .wrapping(Wrapping::WordOrGlyph)
        .width(Length::Fill);
    // The padding keeps the text clear of the scroll bar.
    let content = widget::container(text).padding([
        space.space_xxs,
        space.space_s,
        space.space_xxs,
        space.space_xxs,
    ]);
    if !scrolls {
        return widget::container(content)
            .class(cosmic::theme::Container::Card)
            .width(Length::Fill)
            .into();
    }
    widget::container(widget::scrollable(content).width(Length::Fill))
        .class(cosmic::theme::Container::Card)
        .width(Length::Fill)
        .max_height(max_height)
        .into()
}
