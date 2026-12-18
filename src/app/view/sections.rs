use super::options::{editable, row};
use crate::app::{Message, State};
use crate::apply::Backup;
use crate::boot::BootOptions;
use cosmic::Element;
use cosmic::widget::{button, settings, text};

const SHOWN_BACKUPS: usize = 5;

pub fn all<'a>(state: &'a State, boot: &'a BootOptions) -> Vec<Element<'a, Message>> {
    let mut sections = Vec::new();
    if boot.restart_needed() {
        sections.push(
            text::body("Some saved options are not in use yet. Restart to apply them.").into(),
        );
    }
    sections.push(editable(state, boot));
    for (title, status, options) in [
        ("Active but not saved", "This session only", &boot.unsaved),
        ("Managed by the system", "", &boot.system),
    ] {
        if !options.is_empty() {
            let rows = options.iter().map(|option| row(option, status, None));
            sections.push(settings::section().title(title).extend(rows).into());
        }
    }
    if !state.backups.is_empty() {
        sections.push(backups(&state.backups));
    }
    sections
}

fn backups(backups: &[Backup]) -> Element<'_, Message> {
    let rows = backups.iter().take(SHOWN_BACKUPS).map(|backup| {
        let restore =
            button::standard("Restore").on_press(Message::Restore(backup.options.clone()));
        Element::from(
            settings::item::builder(backup.name.as_str())
                .description(backup.options.join(" "))
                .control(restore),
        )
    });
    settings::section().title("Backups").extend(rows).into()
}
