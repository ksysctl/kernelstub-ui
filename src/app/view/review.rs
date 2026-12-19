use super::details;
use crate::app::{Message, State};
use crate::edit::Changes;
use crate::fl;
use cosmic::Element;
use cosmic::iced::Length;
use cosmic::iced::widget::text::Wrapping;
use cosmic::widget::{self, Id, button, text};

/// Height the dialog needs besides the changes: title, notice, buttons, margins and some room to spare.
const OTHER_HEIGHT: f32 = 300.;
const MIN_HEIGHT: f32 = 80.;

/// The Cancel button of a dialog. Focus starts there, as a stray Enter does nothing harmful.
pub fn cancel_id() -> Id {
    Id::new("dialog-cancel")
}

/// The confirmation before anything is applied.
/// `window_height` bounds the scrolling changes, so Apply and Cancel stay visible.
pub fn review(state: &State, window_height: f32) -> Option<Element<'_, Message>> {
    let space = cosmic::theme::spacing();
    let reviewed = state.reviewed()?;
    let changes = Changes::between(&state.saved(), reviewed);
    let mut lines = Vec::new();
    lines.extend(
        changes
            .added
            .iter()
            .map(|o| fl!("review-add", option = o.as_str())),
    );
    lines.extend(
        changes
            .removed
            .iter()
            .map(|o| fl!("review-remove", option = o.as_str())),
    );
    if changes.reordered {
        lines.push(fl!("review-reorder"));
    }
    lines.extend(
        changes
            .warnings
            .iter()
            .map(|w| fl!("review-warning", warning = w.as_str())),
    );
    lines.push(if reviewed.is_empty() {
        fl!("review-result-none")
    } else {
        fl!("review-result", options = reviewed.join(" "))
    });
    let mut lines: Vec<_> = lines
        .into_iter()
        .map(|line| Element::from(text::body(line).wrapping(Wrapping::WordOrGlyph)))
        .collect();
    lines.push(details::plan(state));

    Some(
        widget::dialog()
            .width(Length::Fill)
            .max_width(570.)
            .title(fl!("review-title"))
            .body(fl!("review-body"))
            .control(
                widget::container(widget::scrollable(
                    // The padding keeps the text clear of the scroll bar.
                    widget::container(
                        widget::column::with_children(lines).spacing(space.space_xxs),
                    )
                    .padding([0, space.space_s, 0, 0])
                    .width(Length::Fill),
                ))
                .max_height((window_height - OTHER_HEIGHT).max(MIN_HEIGHT)),
            )
            .primary_action(button::suggested(fl!("button-apply")).on_press(Message::Apply))
            .secondary_action(
                button::standard(fl!("button-cancel"))
                    .id(cancel_id())
                    .on_press(Message::Cancel),
            )
            .into(),
    )
}
