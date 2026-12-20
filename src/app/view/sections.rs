use super::backups;
use super::options::{editable, row};
use super::suggestions::suggestions;
use crate::app::{Message, State};
use crate::boot::BootOptions;
use crate::fl;
use cosmic::Element;
use cosmic::widget::{settings, text};

pub fn all<'a>(state: &'a State, boot: &'a BootOptions) -> Vec<Element<'a, Message>> {
    let mut sections = Vec::new();
    if boot.restart_needed() {
        sections.push(text::body(fl!("restart-needed")).into());
    }
    sections.extend(suggestions(state));
    sections.push(editable(state, boot));
    for (title, status, options) in [
        (fl!("section-unsaved"), fl!("row-session"), &boot.unsaved),
        (fl!("section-system"), String::new(), &boot.system),
    ] {
        if !options.is_empty() {
            let rows = options
                .iter()
                .map(move |option| row(option.as_str(), status.clone(), None));
            sections.push(settings::section().title(title).extend(rows).into());
        }
    }
    if !state.backups.is_empty() {
        sections.push(backups::list(&state.backups, state.busy()));
    }
    sections
}
