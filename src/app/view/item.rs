use crate::app::Message;
use cosmic::Element;
use cosmic::iced::Length;
use cosmic::iced::widget::text::Wrapping;
use cosmic::widget::{column, settings, text};
use std::borrow::Cow;

/// Like a settings item, but breaks long words without spaces instead of running under the control.
pub fn item<'a>(
    title: impl Into<Cow<'a, str>> + 'a,
    description: impl Into<Cow<'a, str>> + 'a,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    let label = column::with_capacity(2)
        .spacing(2)
        .push(text::body(title).wrapping(Wrapping::WordOrGlyph))
        .push(text::caption(description).wrapping(Wrapping::WordOrGlyph))
        .width(Length::Fill);
    settings::item_row(vec![label.into(), control.into()]).into()
}
