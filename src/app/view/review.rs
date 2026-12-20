use super::details;
use super::dialog::dialog;
use crate::app::{Message, State};
use crate::edit::Changes;
use cosmic::Element;
use cosmic::iced::widget::text::Wrapping;
use cosmic::widget::{self, button, text};

/// The confirmation before anything is applied.
/// The changes scroll in the space left in the window, so the notice, Apply and Cancel stay visible.
pub fn review(state: &State, window_height: f32) -> Option<Element<'_, Message>> {
    let reviewed = state.reviewed()?;
    let changes = Changes::between(&state.saved(), reviewed);
    let mut lines = Vec::new();
    lines.extend(changes.added.iter().map(|o| format!("Add: {o}")));
    lines.extend(changes.removed.iter().map(|o| format!("Remove: {o}")));
    if changes.reordered {
        lines.push("Change the order".into());
    }
    lines.extend(changes.warnings.iter().map(|w| format!("Warning: {w}")));
    lines.push(if reviewed.is_empty() {
        "Result: no options".into()
    } else {
        format!("Result: {}", reviewed.join(" "))
    });
    let mut lines: Vec<_> = lines
        .into_iter()
        .map(|line| Element::from(text::body(line).wrapping(Wrapping::WordOrGlyph)))
        .collect();
    lines.push(details::plan(state));

    Some(dialog(
        "Apply these changes?",
        "A wrong option can stop the computer from starting. \
         The current options are backed up first.",
        widget::column::with_children(lines).spacing(8).into(),
        (
            button::standard("Cancel").on_press(Message::Cancel).into(),
            button::suggested("Apply").on_press(Message::Apply).into(),
        ),
        window_height,
    ))
}
