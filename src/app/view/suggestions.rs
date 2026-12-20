use crate::app::{Message, State};
use crate::edit::Conflict;
use cosmic::Element;
use cosmic::widget::{button, settings, text};

/// Options that work against each other, with a button to fix them.
pub fn suggestions(state: &State) -> Option<Element<'_, Message>> {
    if state.conflicts.is_empty() {
        return None;
    }
    let section = settings::section().title("Suggestions");
    Some(
        section
            .extend(state.conflicts.iter().map(|c| row(c, state.busy())))
            .into(),
    )
}

fn row(conflict: &Conflict, busy: bool) -> Element<'_, Message> {
    match &conflict.fix {
        Some(fix) => settings::item::builder(conflict.problem.as_str())
            .description(format!("Result: {}", fix.options.join(" ")))
            .control(
                button::standard(fix.label.as_str())
                    .on_press_maybe((!busy).then(|| Message::Fix(fix.options.clone()))),
            )
            .into(),
        None => text::body(conflict.problem.as_str()).into(),
    }
}
