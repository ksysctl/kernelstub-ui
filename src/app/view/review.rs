use super::details;
use super::dialog::dialog;
use crate::app::{Message, State};
use crate::edit::Changes;
use crate::fl;
use cosmic::Element;
use cosmic::iced::widget::text::Wrapping;
use cosmic::widget::{self, button, text};

/// The confirmation before anything is applied.
/// The changes scroll in the space left in the window, so the notice, Apply and Cancel stay visible.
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

    Some(dialog(
        fl!("review-title"),
        fl!("review-body"),
        widget::column::with_children(lines)
            .spacing(space.space_xxs)
            .into(),
        button::suggested(fl!("button-apply"))
            .on_press(Message::Apply)
            .into(),
        window_height,
    ))
}
