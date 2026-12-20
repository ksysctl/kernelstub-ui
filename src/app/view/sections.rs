use super::backups;
use super::options::{editable, row};
use super::suggestions::suggestions;
use crate::app::{Message, State};
use crate::boot::BootOptions;
use cosmic::Element;
use cosmic::widget::{settings, text};

pub fn all<'a>(state: &'a State, boot: &'a BootOptions) -> Vec<Element<'a, Message>> {
    let mut sections = Vec::new();
    if boot.restart_needed() {
        sections.push(
            text::body("Some saved changes are not in use yet. Restart to apply them.").into(),
        );
    }
    sections.extend(suggestions(state));
    sections.push(editable(state, boot));
    for (title, status, options) in [
        ("Active but not saved", "This session only", &boot.unsaved),
        ("Managed by the system", "", &boot.system),
    ] {
        if !options.is_empty() {
            let rows = options
                .iter()
                .map(|option| row(option.as_str(), status, None));
            sections.push(settings::section().title(title).extend(rows).into());
        }
    }
    if !state.backups.is_empty() {
        sections.push(backups::list(&state.backups, state.busy()));
    }
    sections
}
