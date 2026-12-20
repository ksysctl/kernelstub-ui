use crate::app::Message;
use crate::fl;
use cosmic::iced::{Alignment, Length};
use cosmic::widget::{self, Id, button, text};
use cosmic::{Element, style};
use std::borrow::Cow;

const WIDTH: f32 = 570.;
/// Space left above and below a dialog that fills the window.
const MARGIN: f32 = 16.;

/// The Cancel button of a dialog. Focus starts there, as a stray Enter does nothing harmful.
pub fn cancel_id() -> Id {
    Id::new("dialog-cancel")
}

/// A dialog like `widget::dialog`, with a Cancel button and a list that scrolls in the height that
/// the title, notice and buttons leave, whatever the text size or translation.
///
/// This relies on how a column that shrinks to its width lays out its children: the ones that
/// fill the width come last. So only `list` may have a width of `Fill`, or the buttons would get
/// what the list leaves. Fixed widths are cut to the window.
pub fn dialog<'a>(
    title: impl Into<Cow<'a, str>> + 'a,
    notice: impl Into<Cow<'a, str>> + 'a,
    list: Element<'a, Message>,
    primary: Element<'a, Message>,
    window_height: f32,
) -> Element<'a, Message> {
    let space = cosmic::theme::spacing();
    let gap = |height: u16| widget::space::vertical().height(Length::Fixed(height.into()));
    // The padding keeps the list clear of the scroll bar.
    let list = widget::container(list)
        .padding([0, space.space_s, 0, 0])
        .width(Length::Fill);
    let buttons = widget::row::with_capacity(2)
        .push(
            button::standard(fl!("button-cancel"))
                .id(cancel_id())
                .on_press(Message::Cancel),
        )
        .push(primary)
        .spacing(space.space_xxs);
    let content = widget::column::with_capacity(7)
        .push(text::title3(title))
        .push(gap(space.space_xxs))
        .push(text::body(notice))
        .push(gap(space.space_s))
        .push(widget::scrollable(list).width(Length::Fill))
        .push(gap(space.space_l))
        // Also makes the dialog as wide as it can be.
        .push(
            widget::container(buttons)
                .width(Length::Fixed(WIDTH))
                .align_x(Alignment::End),
        )
        .width(Length::Shrink);
    widget::container(content)
        .class(style::Container::Dialog(true))
        .padding(space.space_m)
        .max_width(WIDTH)
        .max_height((window_height - 2. * MARGIN).max(0.))
        .into()
}
