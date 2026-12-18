use super::details;
use crate::app::{Message, State};
use crate::edit::Changes;
use cosmic::Element;
use cosmic::widget::{self, button, text};

/// The confirmation before anything is applied.
pub fn review(state: &State) -> Option<Element<'_, Message>> {
    if !state.reviewing {
        return None;
    }
    let changes = Changes::between(&state.saved(), &state.wanted);
    let mut lines = Vec::new();
    lines.extend(changes.added.iter().map(|o| format!("Add: {o}")));
    lines.extend(changes.removed.iter().map(|o| format!("Remove: {o}")));
    if changes.reordered {
        lines.push("Change the order".into());
    }
    lines.extend(changes.warnings.iter().map(|w| format!("Warning: {w}")));
    lines.push(if state.wanted.is_empty() {
        "Result: no options".into()
    } else {
        format!("Result: {}", state.wanted.join(" "))
    });
    let mut lines: Vec<_> = lines
        .into_iter()
        .map(|line| Element::from(text::body(line)))
        .collect();
    lines.push(details::plan(state));

    Some(
        widget::dialog()
            .title("Apply these changes?")
            .body(
                "A wrong option can stop the computer from starting. \
                 The current options are backed up first.",
            )
            .control(widget::column::with_children(lines).spacing(8))
            .primary_action(button::suggested("Apply").on_press(Message::Apply))
            .secondary_action(button::standard("Cancel").on_press(Message::Cancel))
            .into(),
    )
}
