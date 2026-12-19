use super::item::item;
use crate::app::{Message, State};
use crate::apply::{Backup, Backups, SHOWN};
use cosmic::Element;
use cosmic::iced::Length;
use cosmic::iced::widget::text::Wrapping;
use cosmic::widget::{self, button, settings, text};

/// The newest backups, and a way to delete the rest.
pub fn list(backups: &Backups, busy: bool) -> Element<'_, Message> {
    let mut section = settings::section()
        .title("Backups")
        .extend(backups.newest.iter().map(|b| row(b, busy)));
    if !backups.older.is_empty() {
        let delete = button::standard("Delete older")
            .on_press_maybe((!busy).then_some(Message::DeleteOlder));
        let title = format!("Older backups: {}", backups.older.len());
        section = section.add(settings::item(title, delete));
    }
    if !backups.skipped.is_empty() {
        section = section.add(text::caption(skipped(&backups.skipped)));
    }
    section.into()
}

/// A quiet note about files that are not usable backups. The names are listed if there are few.
fn skipped(names: &[String]) -> String {
    let count = names.len();
    let mut note = format!("Not listed because they are unreadable or malformed: {count}");
    if count <= SHOWN {
        note = format!("{note} ({})", names.join(", "));
    }
    note
}

fn row(backup: &Backup, busy: bool) -> Element<'_, Message> {
    let restore = Message::Restore(backup.options.clone());
    let delete = Message::Delete(vec![backup.name.clone()]);
    let buttons = widget::row::with_capacity(2)
        .push(button::standard("Restore").on_press_maybe((!busy).then_some(restore)))
        .push(button::standard("Delete").on_press_maybe((!busy).then_some(delete)))
        .spacing(8);
    item(backup.name.as_str(), backup.options.join(" "), buttons)
}

/// The confirmation before backups are deleted.
pub fn delete(state: &State) -> Option<Element<'_, Message>> {
    let title = match state.deleting().len() {
        0 => return None,
        1 => "Delete this backup?".to_owned(),
        count => format!("Delete {count} backups?"),
    };
    let dialog = widget::dialog()
        .width(Length::Fill)
        .max_width(570.)
        .title(title)
        .body("This cannot be undone. Your current boot options do not change.")
        .primary_action(button::destructive("Delete").on_press(Message::ConfirmDelete))
        .secondary_action(
            button::standard("Cancel")
                .id(super::cancel_id())
                .on_press(Message::Cancel),
        );
    let name = |name| text::body(name).wrapping(Wrapping::WordOrGlyph);
    Some(match state.deleting() {
        [only] => dialog.control(name(only.as_str())).into(),
        names => {
            let names: Vec<Element<'_, Message>> =
                names.iter().map(|n| name(n.as_str()).into()).collect();
            let list = widget::scrollable(widget::column::with_children(names));
            dialog
                .control(widget::container(list.width(Length::Fill)).max_height(160.))
                .into()
        }
    })
}
