use super::item::item;
use crate::app::{Message, State};
use crate::apply::{Backup, Backups, SHOWN};
use crate::fl;
use cosmic::Element;
use cosmic::iced::Length;
use cosmic::iced::widget::text::Wrapping;
use cosmic::widget::{self, button, settings, text};

/// The newest backups, and a way to delete the rest.
pub fn list(backups: &Backups, busy: bool) -> Element<'_, Message> {
    let mut section = settings::section()
        .title(fl!("section-backups"))
        .extend(backups.newest.iter().map(|b| row(b, busy)));
    if !backups.older.is_empty() {
        let delete = button::standard(fl!("button-delete-older"))
            .on_press_maybe((!busy).then_some(Message::DeleteOlder));
        let title = fl!("backups-older", count = backups.older.len());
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
    let mut note = fl!("backups-skipped", count = count);
    if count <= SHOWN {
        note = fl!(
            "backups-skipped-names",
            note = note,
            names = names.join(", ")
        );
    }
    note
}

fn row(backup: &Backup, busy: bool) -> Element<'_, Message> {
    let restore = Message::Restore(backup.options.clone());
    let delete = Message::Delete(vec![backup.name.clone()]);
    let buttons = widget::row::with_capacity(2)
        .push(button::standard(fl!("button-restore")).on_press_maybe((!busy).then_some(restore)))
        .push(button::standard(fl!("button-delete")).on_press_maybe((!busy).then_some(delete)))
        .spacing(cosmic::theme::spacing().space_xxs);
    item(backup.name.as_str(), backup.options.join(" "), buttons)
}

/// The confirmation before backups are deleted.
pub fn delete(state: &State) -> Option<Element<'_, Message>> {
    let count = state.deleting().len();
    if count == 0 {
        return None;
    }
    let dialog = widget::dialog()
        .width(Length::Fill)
        .max_width(570.)
        .title(fl!("delete-title", count = count))
        .body(fl!("delete-body"))
        .primary_action(button::destructive(fl!("button-delete")).on_press(Message::ConfirmDelete))
        .secondary_action(
            button::standard(fl!("button-cancel"))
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
