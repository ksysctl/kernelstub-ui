use crate::app::{Message, State};
use crate::apply::Backup;
use cosmic::Element;
use cosmic::widget::{self, button, settings, text};

const SHOWN: usize = 5;

/// The newest backups, and a way to delete the rest.
pub fn list(backups: &[Backup], busy: bool) -> Element<'_, Message> {
    let (newest, older) = backups.split_at(backups.len().min(SHOWN));
    let mut section = settings::section()
        .title("Backups")
        .extend(newest.iter().map(|b| row(b, busy)));
    if !older.is_empty() {
        let names = older.iter().map(|b| b.name.clone()).collect();
        let delete = button::standard("Delete older")
            .on_press_maybe((!busy).then_some(Message::Delete(names)));
        let title = format!("Older backups: {}", older.len());
        section = section.add(settings::item(title, delete));
    }
    section.into()
}

fn row(backup: &Backup, busy: bool) -> Element<'_, Message> {
    let restore = Message::Restore(backup.options.clone());
    let delete = Message::Delete(vec![backup.name.clone()]);
    let buttons = widget::row::with_capacity(2)
        .push(button::standard("Restore").on_press_maybe((!busy).then_some(restore)))
        .push(button::standard("Delete").on_press_maybe((!busy).then_some(delete)))
        .spacing(8);
    settings::item::builder(backup.name.as_str())
        .description(backup.options.join(" "))
        .control(buttons)
        .into()
}

/// The confirmation before backups are deleted.
pub fn delete(state: &State) -> Option<Element<'_, Message>> {
    let title = match state.deleting().len() {
        0 => return None,
        1 => "Delete this backup?".to_owned(),
        count => format!("Delete {count} backups?"),
    };
    let dialog = widget::dialog()
        .title(title)
        .body("This cannot be undone. Your current boot options do not change.")
        .primary_action(button::destructive("Delete").on_press(Message::ConfirmDelete))
        .secondary_action(button::standard("Cancel").on_press(Message::Cancel));
    Some(match state.deleting() {
        [name] => dialog.control(text::body(name.as_str())).into(),
        _ => dialog.into(),
    })
}
