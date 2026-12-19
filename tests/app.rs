//! Tests the window's behaviour without opening it. Nothing here runs kernelstub.

use kernelstub_ui::app::{Activity, Message, Request, State};
use kernelstub_ui::apply::{Backup, Backups, Outcome, Saved};
use kernelstub_ui::boot::BootOptions;
use kernelstub_ui::edit::rows;

/// Starts with `quiet splash` saved.
fn state() -> State {
    let config = r#"{"default": {"kernel_options": ["quiet", "splash"]}}"#;
    let boot = BootOptions::parse(config, "ro quiet splash").unwrap();
    State::new(Ok(boot), Backups::default())
}

fn only(backup: Backup) -> Backups {
    Backups {
        newest: vec![backup],
        ..Backups::default()
    }
}

fn add(state: &mut State, input: &str) {
    state.update(Message::Input(input.into()));
    state.update(Message::Add);
}

fn list(options: &[&str]) -> Vec<String> {
    options.iter().map(|o| (*o).to_owned()).collect()
}

fn failed_with(reason: &str, saved: Saved) -> Message {
    Message::Applied(Outcome {
        result: Err(reason.into()),
        log: "step".into(),
        saved,
    })
}

fn failed(reason: &str) -> Message {
    failed_with(reason, Saved::Unchanged)
}

#[test]
fn starts_without_changes() {
    let state = state();
    assert_eq!(state.wanted, ["quiet", "splash"]);
    assert!(!state.changed());
}

#[test]
fn adds_several_options_at_once() {
    let mut state = state();
    add(&mut state, " nomodeset  loglevel=3 ");
    assert_eq!(state.wanted, ["quiet", "splash", "nomodeset", "loglevel=3"]);
    assert!(state.input.is_empty());
}

#[test]
fn adds_nothing_if_one_option_is_rejected() {
    let mut state = state();
    add(&mut state, "nomodeset root=/dev/sda1");
    assert!(!state.changed());
    assert!(state.notice.is_some());
    assert_eq!(state.input, "nomodeset root=/dev/sda1");
}

#[test]
fn removed_options_can_be_put_back() {
    let mut state = state();
    state.update(Message::Remove(0));
    assert_eq!(state.wanted, ["splash"]);
    state.update(Message::PutBack(0));
    assert!(!state.changed());
}

#[test]
fn restoring_a_backup_asks_for_review_first() {
    let mut state = state();
    assert_eq!(state.update(Message::Restore(list(&["old"]))), None);
    assert_eq!(state.wanted, ["quiet", "splash"]);
    assert_eq!(state.reviewed(), Some(&list(&["old"])[..]));
    assert!(!state.busy());
}

#[test]
fn restoring_an_identical_backup_does_nothing() {
    let mut state = state();
    state.update(Message::Restore(list(&["quiet", "splash"])));
    assert!(state.reviewed().is_none());
    assert!(state.notice.is_some());
}

#[test]
fn an_identical_backup_keeps_pending_changes() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Restore(list(&["quiet", "splash"])));
    assert!(state.reviewed().is_none());
    assert!(state.notice.is_some());
    assert_eq!(state.wanted, ["quiet", "splash", "nomodeset"]);
}

#[test]
fn cancelling_a_restore_keeps_the_draft_and_typed_text() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Input("deb".into()));
    state.update(Message::Restore(list(&["old"])));
    assert_eq!(state.reviewed(), Some(&list(&["old"])[..]));
    state.update(Message::Cancel);
    assert!(state.reviewed().is_none());
    assert_eq!(state.wanted, ["quiet", "splash", "nomodeset"]);
    assert_eq!(state.input, "deb");
}

#[test]
fn a_confirmed_restore_requests_exactly_the_reviewed_options() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Input("deb".into()));
    state.update(Message::Restore(list(&["old"])));
    let request = Request::Apply {
        saved: list(&["quiet", "splash"]),
        wanted: list(&["old"]),
    };
    assert_eq!(state.update(Message::Apply), Some(request));
    assert!(state.busy());
    assert_eq!(state.input, "deb");
    state.update(failed("Not authorized."));
    assert_eq!(state.wanted, ["old"], "kept for another try");
    assert!(state.changed());
}

#[test]
fn apply_without_a_review_does_nothing() {
    let mut state = state();
    add(&mut state, "nomodeset");
    assert_eq!(state.update(Message::Apply), None);
    assert!(!state.busy());
}

#[test]
fn cancelling_keeps_the_changes() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    assert_eq!(state.reviewed(), Some(&state.wanted[..]));
    state.update(Message::Cancel);
    assert!(state.reviewed().is_none());
    assert!(state.changed());
}

#[test]
fn only_apply_requests_a_change() {
    let mut state = state();
    add(&mut state, "nomodeset");
    assert_eq!(state.update(Message::Review), None);
    let request = Request::Apply {
        saved: list(&["quiet", "splash"]),
        wanted: list(&["quiet", "splash", "nomodeset"]),
    };
    assert_eq!(state.update(Message::Apply), Some(request));
    assert!(state.busy());
}

#[test]
fn ignores_input_while_applying() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    state.update(Message::Apply);
    assert_eq!(state.update(Message::Apply), None);
    state.update(Message::Remove(0));
    assert_eq!(state.wanted, ["quiet", "splash", "nomodeset"]);
}

#[test]
fn a_failed_change_can_be_tried_again() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    state.update(Message::Apply);
    state.update(failed("Not authorized."));
    assert!(!state.busy());
    assert!(state.changed());
    assert_eq!(state.notice.as_deref(), Some("Not authorized."));
    assert!(!state.reload_offered);
}

#[test]
fn a_failure_that_may_have_changed_the_options_offers_a_reload() {
    for saved in [Saved::Requested, Saved::Different, Saved::Unknown] {
        let mut state = state();
        add(&mut state, "nomodeset");
        state.update(Message::Review);
        state.update(Message::Apply);
        state.update(failed_with("Failed.", saved));
        assert!(state.reload_offered, "{saved:?}");
        assert!(state.changed(), "pending changes are kept");

        // Reloading keeps the log and ends the offer.
        state.update(Message::Reload);
        assert!(!state.reload_offered);
        assert_eq!(state.log, "step");

        // A later reload does not keep it.
        state.update(loaded());
        state.update(Message::Reload);
        assert!(state.log.is_empty());
    }
}

#[test]
fn applying_again_ends_the_offer_to_reload() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    state.update(Message::Apply);
    state.update(failed_with("Failed.", Saved::Different));
    state.update(Message::Review);
    state.update(Message::Apply);
    assert!(!state.reload_offered);
}

#[test]
fn details_are_hidden_until_asked_for() {
    let mut state = state();
    assert!(!state.show_details);
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    state.update(Message::Apply);
    state.update(failed("Not authorized."));
    assert_eq!(state.log, "step");

    state.update(Message::ShowDetails(true));
    assert!(state.show_details);
    state.update(Message::ExpandDetails(true));
    assert!(state.expand_details);
    assert!(state.notice.is_some(), "the result stays visible");
}

#[test]
fn deleting_backups_needs_confirmation() {
    let mut state = state();
    let names = list(&["first", "second"]);
    assert_eq!(state.update(Message::Delete(names.clone())), None);
    state.update(Message::Cancel);
    assert!(state.deleting().is_empty());

    state.update(Message::Delete(names.clone()));
    let request = state.update(Message::ConfirmDelete);
    assert_eq!(request, Some(Request::DeleteBackups(names)));
    assert!(state.deleting().is_empty());
}

#[test]
fn deleting_backups_keeps_pending_changes() {
    let mut state = state();
    add(&mut state, "nomodeset");
    let left = Backup {
        name: "left".into(),
        options: Vec::new(),
    };
    let delete = |state: &mut State, message| {
        state.update(Message::Delete(list(&["first"])));
        state.update(Message::ConfirmDelete);
        state.update(message);
    };
    delete(
        &mut state,
        Message::Deleted(Some(only(left.clone())), Ok(())),
    );
    assert_eq!(state.backups.newest, [left]);
    assert!(state.changed());

    delete(
        &mut state,
        Message::Deleted(None, Err("No permission.".into())),
    );
    assert_eq!(state.notice.as_deref(), Some("No permission."));
    assert_eq!(state.backups.newest.len(), 1);

    delete(
        &mut state,
        Message::Deleted(Some(Backups::default()), Err("Half done.".into())),
    );
    assert_eq!(state.notice.as_deref(), Some("Half done."));
    assert!(state.backups.is_empty());
}

#[test]
fn dragging_changes_the_order() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Drag(0));
    state.update(Message::DragOver(1));
    // The window may report the same position twice.
    state.update(Message::DragOver(1));
    assert_eq!(state.wanted, ["splash", "quiet", "nomodeset"]);
    state.update(Message::DragOver(2));
    state.update(Message::Drop);
    assert_eq!(state.wanted, ["splash", "nomodeset", "quiet"]);

    state.update(Message::DragOver(0));
    assert_eq!(state.wanted, ["splash", "nomodeset", "quiet"]);
}

fn three() -> State {
    let mut state = state();
    add(&mut state, "nomodeset");
    state
}

#[test]
fn moving_with_buttons_changes_the_order() {
    let mut state = three();
    state.update(Message::MoveDown(0));
    assert_eq!(state.wanted, ["splash", "quiet", "nomodeset"]);
    state.update(Message::MoveUp(2));
    assert_eq!(state.wanted, ["splash", "nomodeset", "quiet"]);
    // A first row cannot go up and a last row cannot go down.
    state.update(Message::MoveUp(0));
    state.update(Message::MoveDown(2));
    assert_eq!(state.wanted, ["splash", "nomodeset", "quiet"]);
    assert_eq!(state.accepted_move(&Message::MoveUp(0)), None);
    assert_eq!(state.accepted_move(&Message::MoveDown(2)), None);
    assert_eq!(state.accepted_move(&Message::MoveUp(1)), Some((1, 0)));
    assert_eq!(state.accepted_move(&Message::MoveDown(1)), Some((1, 2)));
}

#[test]
fn a_single_row_cannot_move() {
    let mut state = state();
    state.update(Message::Fix(list(&["quiet"])));
    for message in [Message::MoveUp(0), Message::MoveDown(0)] {
        assert_eq!(state.accepted_move(&message), None);
        state.update(message);
    }
    assert_eq!(state.wanted, ["quiet"]);
}

#[test]
fn moves_outside_the_list_are_ignored() {
    let mut state = three();
    for message in [
        Message::MoveUp(3),
        Message::MoveUp(99),
        Message::MoveDown(99),
    ] {
        assert_eq!(state.accepted_move(&message), None);
        state.update(message);
    }
    assert_eq!(state.wanted, ["quiet", "splash", "nomodeset"]);
    state.update(Message::Drag(0));
    state.update(Message::DragOver(9));
    state.update(Message::DragOver(1));
    assert_eq!(state.wanted, ["splash", "quiet", "nomodeset"]);
}

#[test]
fn a_keyboard_move_gives_the_result_of_a_drag() {
    for (from, to) in [(0, 1), (1, 0), (1, 2), (2, 1)] {
        let (mut dragged, mut moved) = (three(), three());
        dragged.update(Message::Drag(from));
        dragged.update(Message::DragOver(to));
        dragged.update(Message::Drop);
        moved.update(if to < from {
            Message::MoveUp(from)
        } else {
            Message::MoveDown(from)
        });
        assert_eq!(moved.wanted, dragged.wanted);
        assert_eq!(moved.dragging, None);
    }
}

#[test]
fn a_keyboard_move_refreshes_conflicts_and_the_notice_at_once() {
    let mut state = state();
    state.update(Message::Fix(list(&["loglevel=0", "quiet"])));
    assert_eq!(state.conflicts.len(), 1);
    state.notice = Some("Old.".into());
    state.update(Message::MoveDown(0));
    assert_eq!(state.wanted, ["quiet", "loglevel=0"]);
    assert!(state.conflicts.is_empty());
    assert_eq!(state.notice, None);
}

#[test]
fn duplicates_move_one_at_a_time() {
    let config = r#"{"default": {"kernel_options": ["a", "b", "a"]}}"#;
    let boot = BootOptions::parse(config, "ro a b a").unwrap();
    let mut state = State::new(Ok(boot), Backups::default());
    state.update(Message::MoveDown(0));
    assert_eq!(state.wanted, ["b", "a", "a"]);
    assert_eq!(state.accepted_move(&Message::MoveDown(1)), Some((1, 2)));
    state.update(Message::MoveDown(1));
    assert_eq!(state.wanted, ["b", "a", "a"]);
    state.update(Message::MoveUp(2));
    assert_eq!(state.wanted, ["b", "a", "a"]);
    state.update(Message::MoveUp(1));
    assert_eq!(state.wanted, ["a", "b", "a"]);
}

#[test]
fn managed_options_do_not_move_but_can_be_passed() {
    let config = r#"{"default": {"kernel_options": ["root=old", "quiet", "splash"]}}"#;
    let boot = BootOptions::parse(config, "ro quiet splash").unwrap();
    let mut state = State::new(Ok(boot), Backups::default());
    assert_eq!(state.accepted_move(&Message::MoveDown(0)), None);
    state.update(Message::MoveDown(0));
    assert_eq!(state.wanted, ["root=old", "quiet", "splash"]);
    state.update(Message::MoveUp(1));
    assert_eq!(state.wanted, ["quiet", "root=old", "splash"]);
    assert_eq!(state.accepted_move(&Message::MoveUp(1)), None);
}

#[test]
fn removing_while_dragging_ends_the_drag() {
    let mut state = state();
    state.update(Message::Drag(1));
    state.update(Message::Remove(1));
    state.update(Message::DragOver(0));
    assert_eq!(state.wanted, ["quiet"]);
}

#[test]
fn a_fix_is_not_applied_until_reviewed() {
    let mut state = state();
    assert_eq!(state.update(Message::Fix(list(&["quiet"]))), None);
    assert_eq!(state.wanted, ["quiet"]);
    assert!(state.changed());
    assert!(!state.busy());
}

#[test]
fn rows_do_not_jump_while_dragging() {
    let mut state = state();
    state.update(Message::Fix(list(&["loglevel=0", "quiet"])));
    assert_eq!(state.conflicts.len(), 1);
    state.notice = Some("Saved.".into());

    state.update(Message::Drag(0));
    state.update(Message::DragOver(1));
    assert_eq!(state.wanted, ["quiet", "loglevel=0"]);
    assert_eq!(state.conflicts.len(), 1);
    assert!(state.notice.is_some());

    state.update(Message::Drop);
    assert!(state.conflicts.is_empty());
}

#[test]
fn removes_and_restores_each_duplicate_on_its_own() {
    let config = r#"{"default": {"kernel_options": ["a", "b", "a"]}}"#;
    let boot = BootOptions::parse(config, "ro a b a").unwrap();
    let new = || State::new(Ok(boot.clone()), Backups::default());
    for (position, left) in [(0, ["b", "a"]), (2, ["a", "b"])] {
        let mut state = new();
        state.update(Message::Remove(position));
        assert_eq!(state.wanted, left);
        state.update(Message::PutBack(position));
        assert_eq!(state.wanted, ["a", "b", "a"]);
        assert!(!state.changed());
    }
}

#[test]
fn ignores_a_stale_position() {
    let mut state = state();
    state.update(Message::Remove(5));
    state.update(Message::PutBack(5));
    state.update(Message::PutBack(0));
    assert_eq!(state.wanted, ["quiet", "splash"]);
}

#[test]
fn restoring_a_bad_backup_shows_why_and_keeps_the_draft() {
    for bad in ["root=example", "initrd=x", "ro", "a=\"b\""] {
        let mut state = state();
        add(&mut state, "nomodeset");
        state.update(Message::Restore(list(&["splash", bad])));
        assert!(state.notice.is_some(), "{bad}");
        assert_eq!(state.wanted, ["quiet", "splash", "nomodeset"]);
        assert!(state.reviewed().is_none());
    }
}

#[test]
fn restoring_a_valid_backup_with_an_unchanged_legacy_entry_works() {
    let config = r#"{"default": {"kernel_options": ["root=old", "quiet"]}}"#;
    let boot = BootOptions::parse(config, "ro quiet").unwrap();
    let mut state = State::new(Ok(boot), Backups::default());
    state.update(Message::Restore(list(&["root=old", "quiet", "nomodeset"])));
    let reviewed = list(&["root=old", "quiet", "nomodeset"]);
    assert_eq!(state.reviewed(), Some(&reviewed[..]));
}

#[test]
fn managed_saved_options_cannot_be_removed_or_dragged() {
    let config = r#"{"default": {"kernel_options": ["root=old", "quiet"]}}"#;
    let boot = BootOptions::parse(config, "ro quiet").unwrap();
    let mut state = State::new(Ok(boot), Backups::default());
    state.update(Message::Remove(0));
    state.update(Message::Drag(0));
    assert_eq!(state.wanted, ["root=old", "quiet"]);
    assert_eq!(state.dragging, None);
    state.update(Message::Drag(1));
    state.update(Message::DragOver(0));
    assert_eq!(state.wanted, ["quiet", "root=old"]);
}

fn applying() -> State {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    state.update(Message::Apply);
    state
}

fn deleting() -> State {
    let mut state = state();
    state.update(Message::Delete(list(&["first"])));
    state.update(Message::ConfirmDelete);
    state
}

fn a_backup() -> Backup {
    Backup {
        name: "left".into(),
        options: Vec::new(),
    }
}

#[test]
fn confirming_a_deletion_twice_requests_it_once() {
    let mut state = state();
    state.update(Message::Delete(list(&["first"])));
    assert_eq!(state.deleting(), ["first"]);
    let request = Request::DeleteBackups(list(&["first"]));
    assert_eq!(state.update(Message::ConfirmDelete), Some(request));
    assert_eq!(state.activity, Activity::Deleting);
    assert!(state.busy());
    assert_eq!(state.update(Message::ConfirmDelete), None);
    assert_eq!(state.activity, Activity::Deleting);
}

#[test]
fn confirming_without_asking_does_nothing() {
    let mut state = state();
    assert_eq!(state.update(Message::ConfirmDelete), None);
    assert_eq!(state.activity, Activity::Idle);
    state.update(Message::Delete(list(&["first"])));
    state.update(Message::Cancel);
    assert_eq!(state.update(Message::ConfirmDelete), None);
    assert_eq!(state.activity, Activity::Idle);
}

#[test]
fn applying_twice_requests_it_once() {
    let mut state = applying();
    assert_eq!(state.update(Message::Apply), None);
    assert_eq!(state.update(Message::Review), None);
    assert_eq!(state.activity, Activity::Applying);
}

#[test]
fn nothing_can_be_applied_during_a_deletion() {
    let mut state = deleting();
    assert_eq!(state.update(Message::Apply), None);
    assert_eq!(state.update(Message::Review), None);
    assert_eq!(state.update(Message::Apply), None);
    assert_eq!(state.activity, Activity::Deleting);
}

#[test]
fn a_deletion_cannot_start_during_an_apply() {
    let mut state = applying();
    assert_eq!(state.update(Message::Delete(list(&["first"]))), None);
    assert_eq!(state.update(Message::ConfirmDelete), None);
    assert_eq!(state.activity, Activity::Applying);
}

#[test]
fn nothing_changes_while_busy_except_details() {
    let messages = || {
        [
            Message::Reload,
            Message::Discard,
            Message::Input("x".into()),
            Message::Add,
            Message::Remove(0),
            Message::PutBack(0),
            Message::Drag(0),
            Message::MoveUp(1),
            Message::MoveDown(0),
            Message::Fix(list(&["a"])),
            Message::Restore(list(&["old"])),
            Message::Review,
            Message::Cancel,
        ]
    };
    for mut state in [applying(), deleting()] {
        state.notice = Some("note".into());
        state.update(Message::Input("typed".into()));
        let activity = format!("{:?}", state.activity);
        let (wanted, input) = (state.wanted.clone(), state.input.clone());
        for message in messages() {
            assert_eq!(state.update(message), None);
            assert_eq!(state.wanted, wanted);
            assert_eq!(state.input, input);
            assert_eq!(state.dragging, None);
            assert_eq!(state.notice.as_deref(), Some("note"));
            assert_eq!(format!("{:?}", state.activity), activity);
        }
        state.update(Message::ShowDetails(true));
        state.update(Message::ExpandDetails(true));
        assert!(state.show_details && state.expand_details);
        assert!(state.busy());
    }
}

#[test]
fn starting_an_operation_ends_a_drag() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    state.dragging = Some(0);
    state.update(Message::Apply);
    assert_eq!(state.dragging, None);
}

#[test]
fn stale_completions_are_ignored_completely() {
    let ok = || Message::Applied(Outcome::stopped("The worker stopped.".into()));
    let deleted = || Message::Deleted(Some(only(a_backup())), Err("Late.".into()));
    // Nothing is running.
    let mut idle = state();
    idle.log = "old".into();
    idle.update(ok());
    idle.update(deleted());
    assert_eq!(idle.activity, Activity::Idle);
    assert_eq!((idle.notice.as_ref(), idle.log.as_str()), (None, "old"));
    assert!(idle.backups.is_empty());
    // The other kind is running.
    let mut applying = applying();
    applying.update(deleted());
    assert_eq!(applying.activity, Activity::Applying);
    assert!(applying.notice.is_none() && applying.backups.is_empty());
    let mut deleting = deleting();
    deleting.update(failed("Late."));
    assert_eq!(deleting.activity, Activity::Deleting);
    assert!(deleting.notice.is_none() && deleting.log.is_empty());
    // A second completion after the first.
    deleting.update(Message::Deleted(Some(Backups::default()), Ok(())));
    deleting.update(deleted());
    assert!(deleting.backups.is_empty() && deleting.notice.is_none());
}

#[test]
fn a_failed_deletion_recovers() {
    let mut state = deleting();
    state.update(Message::Deleted(None, Err("No permission.".into())));
    assert!(!state.busy());
    assert_eq!(state.notice.as_deref(), Some("No permission."));
    assert!(state.deleting().is_empty());
    state.update(Message::Delete(list(&["first"])));
    assert!(state.update(Message::ConfirmDelete).is_some());
}

#[test]
fn a_finished_deletion_recovers() {
    let mut state = deleting();
    state.update(Message::Deleted(Some(only(a_backup())), Ok(())));
    assert_eq!(state.activity, Activity::Idle);
    assert_eq!(state.backups.newest, [a_backup()]);
    add(&mut state, "nomodeset");
    assert!(state.changed());
}

#[test]
fn a_finished_apply_recovers() {
    let mut state = applying();
    state.update(failed("Not authorized."));
    assert_eq!(state.activity, Activity::Idle);
    state.update(Message::Remove(0));
    assert_eq!(state.wanted, ["splash", "nomodeset"]);
    state.update(Message::Review);
    assert!(state.update(Message::Apply).is_some());
}

#[test]
fn a_stopped_worker_recovers() {
    let mut state = applying();
    state.update(Message::Applied(Outcome::stopped(
        "The worker stopped.".into(),
    )));
    assert!(!state.busy());
    assert!(state.changed());
    let mut state = deleting();
    state.update(Message::Deleted(None, Err("The worker stopped.".into())));
    assert!(!state.busy());
}

#[test]
fn escape_closes_only_open_dialogs() {
    let mut state = state();
    assert!(!state.dialog_open());
    state.update(Message::Delete(list(&["first"])));
    assert!(state.dialog_open());
    state.update(Message::Cancel);
    state.update(Message::Review);
    assert!(state.dialog_open());
    state.update(Message::Apply);
    assert!(!state.dialog_open());
}

fn loaded() -> Message {
    let config = r#"{"default": {"kernel_options": ["quiet", "splash"]}}"#;
    Message::Loaded(
        Ok(BootOptions::parse(config, "ro quiet splash").unwrap()),
        Backups::default(),
    )
}

#[test]
fn the_window_starts_loading_and_renders_nothing_wrong_meanwhile() {
    let mut state = State::loading();
    assert_eq!(state.activity, Activity::Loading);
    assert!(state.busy() && !state.loaded);
    assert!(state.boot.is_ok(), "no error while waiting");
    assert!(!state.changed());
    // Nothing happens until the load arrives, except details.
    assert_eq!(state.update(Message::Add), None);
    assert_eq!(state.update(Message::Reload), None);
    state.update(Message::ShowDetails(true));
    assert!(state.show_details);

    state.update(loaded());
    assert_eq!(state.activity, Activity::Idle);
    assert!(state.loaded && !state.busy());
    assert_eq!(state.wanted, ["quiet", "splash"]);
}

#[test]
fn a_load_is_only_accepted_while_loading() {
    let mut state = state();
    state.notice = Some("note".into());
    state.update(loaded());
    assert_eq!(state.activity, Activity::Idle);
    assert_eq!(state.notice.as_deref(), Some("note"));
    let mut applying = applying();
    applying.update(loaded());
    assert_eq!(applying.activity, Activity::Applying);
    assert!(applying.changed());
}

#[test]
fn reloading_waits_for_the_worker_and_keeps_the_user_state() {
    let mut state = state();
    state.update(Message::Input("typed".into()));
    state.update(Message::ShowDetails(true));
    state.update(Message::ExpandDetails(true));
    add(&mut state, "nomodeset");
    state.update(Message::Input("typed".into()));
    assert_eq!(state.update(Message::Discard), Some(Request::Load));
    assert_eq!(state.activity, Activity::Loading);
    assert!(state.loaded, "the old content stays while loading");
    assert_eq!(state.update(Message::Add), None);
    state.update(loaded());
    assert_eq!(state.wanted, ["quiet", "splash"]);
    assert_eq!(state.input, "typed");
    assert!(state.show_details && state.expand_details);
    assert!(!state.changed());
}

#[test]
fn a_successful_apply_loads_and_keeps_the_notice_and_log() {
    let mut state = applying();
    let outcome = Outcome {
        result: Ok(()),
        log: "step".into(),
        saved: Saved::Requested,
    };
    state.input = "typed".into();
    assert_eq!(state.update(Message::Applied(outcome)), Some(Request::Load));
    assert_eq!(state.activity, Activity::Loading);
    state.update(loaded());
    assert_eq!(
        state.notice.as_deref(),
        Some("Saved. Restart to use the new options.")
    );
    assert_eq!(state.log, "step");
    assert_eq!(state.input, "typed");
    assert!(!state.changed());
}

#[test]
fn a_failed_load_shows_the_error_and_keeps_backup_problems_apart() {
    let mut state = state();
    state.update(Message::Reload);
    let backups = Backups {
        problem: Some("No permission.".into()),
        ..Backups::default()
    };
    state.update(Message::Loaded(Err("No file.".into()), backups));
    assert_eq!(state.boot.as_ref().unwrap_err(), "No file.");
    assert_eq!(state.backups.problem.as_deref(), Some("No permission."));
    assert!(state.wanted.is_empty(), "no stale options to edit");
    assert!(!state.busy());
}

fn with_older() -> State {
    let mut state = state();
    state.backups = Backups {
        older: list(&["a", "b", "c"]),
        ..Backups::default()
    };
    state
}

#[test]
fn deleting_older_backups_checks_them_first() {
    let mut state = with_older();
    assert_eq!(
        state.update(Message::DeleteOlder),
        Some(Request::CheckBackups(list(&["a", "b", "c"])))
    );
    assert_eq!(state.activity, Activity::CheckingBackups);
    assert!(state.busy());
    assert_eq!(state.update(Message::DeleteOlder), None);

    state.update(Message::Checked(Ok((list(&["a", "c"]), list(&["b"])))));
    assert_eq!(state.deleting(), ["a", "c"]);
    assert_eq!(state.backups.older, ["a", "c"]);
    assert_eq!(state.backups.skipped, ["b"]);
    assert_eq!(
        state.update(Message::ConfirmDelete),
        Some(Request::DeleteBackups(list(&["a", "c"])))
    );
}

#[test]
fn no_valid_older_backup_means_a_notice_instead_of_a_dialog() {
    let mut state = with_older();
    state.update(Message::DeleteOlder);
    state.update(Message::Checked(Ok((Vec::new(), list(&["a", "b", "c"])))));
    assert_eq!(state.activity, Activity::Idle);
    assert!(state.notice.is_some());
    assert!(state.backups.older.is_empty());
    assert_eq!(state.backups.skipped.len(), 3);
}

#[test]
fn a_check_is_only_accepted_while_checking() {
    let mut state = with_older();
    state.update(Message::Checked(Ok((list(&["a"]), Vec::new()))));
    assert_eq!(state.activity, Activity::Idle);
    assert_eq!(state.backups.older.len(), 3);
}

#[test]
fn nothing_to_delete_older_does_nothing() {
    let mut state = state();
    assert_eq!(state.update(Message::DeleteOlder), None);
    assert_eq!(state.activity, Activity::Idle);
}

#[test]
fn a_failed_check_shows_why_and_blames_no_backup() {
    let mut state = state();
    state.backups.older = list(&["old"]);
    state.update(Message::DeleteOlder);
    state.update(Message::Checked(Err("No home folder.".into())));
    assert_eq!(state.notice.as_deref(), Some("No home folder."));
    assert_eq!(state.activity, Activity::Idle);
    assert_eq!(state.backups.older, ["old"]);
    assert!(state.backups.skipped.is_empty());
}

#[test]
fn conflicts_follow_every_change_of_the_wanted_options() {
    let mut state = state();
    add(&mut state, "debug");
    assert_eq!(state.conflicts.len(), 1);
    state.update(Message::Remove(2));
    assert!(state.conflicts.is_empty());

    // A removed option that conflicts comes back with its conflict.
    state.update(Message::Fix(list(&["quiet", "debug"])));
    assert_eq!(state.conflicts.len(), 1);
    state.update(Message::Remove(1));
    assert!(state.conflicts.is_empty());
    state.update(Message::Fix(list(&["debug"])));
    state.update(Message::PutBack(0));
    assert_eq!(state.wanted, ["quiet", "debug"]);
    assert_eq!(state.conflicts.len(), 1);

    // Reloading starts again from the saved options.
    state.update(Message::Reload);
    state.update(loaded());
    assert!(state.conflicts.is_empty());
}

#[test]
fn typing_and_toggling_details_keep_the_conflicts_and_the_changes() {
    let mut state = state();
    add(&mut state, "debug");
    let conflicts = state.conflicts.clone();
    assert!(state.changed());

    state.update(Message::Input("nomod".into()));
    state.update(Message::ShowDetails(true));
    state.update(Message::ExpandDetails(true));
    assert_eq!(state.conflicts, conflicts);
    assert_eq!(state.wanted, ["quiet", "splash", "debug"]);
    assert!(state.changed());
}

#[test]
fn a_rejected_add_keeps_the_conflicts_and_the_wanted_options() {
    let mut state = state();
    add(&mut state, "debug");
    let conflicts = state.conflicts.clone();
    add(&mut state, "debug");
    assert!(state.notice.is_some());
    assert_eq!(state.wanted, ["quiet", "splash", "debug"]);
    assert_eq!(state.conflicts, conflicts);
}

#[test]
fn changed_compares_with_the_saved_options() {
    let mut state = state();
    assert!(!state.changed());
    state.update(Message::Remove(0));
    assert!(state.changed());
    state.update(Message::PutBack(0));
    assert!(!state.changed());
    // Options that could not be read have nothing saved.
    let mut broken = State::new(Err("unreadable".into()), Backups::default());
    assert!(!broken.changed());
    add(&mut broken, "quiet");
    assert!(broken.changed());
}

#[test]
fn a_restore_shows_the_conflicts_of_its_options_only_once_applied() {
    let mut state = state();
    state.update(Message::Restore(list(&["quiet", "debug"])));
    assert!(state.conflicts.is_empty());
    state.update(Message::Apply);
    assert_eq!(state.wanted, ["quiet", "debug"]);
    assert_eq!(state.conflicts.len(), 1);
}

#[test]
fn a_dialog_refuses_keyboard_moves_and_keeps_the_order() {
    let dialogs = [
        Message::Review,
        Message::Restore(list(&["old"])),
        Message::Delete(list(&["backup"])),
    ];
    for open in dialogs {
        let mut state = three();
        state.update(Message::MoveDown(0));
        let order = state.wanted.clone();
        state.update(open.clone());
        assert!(state.dialog_open(), "{open:?}");
        for message in [Message::MoveUp(1), Message::MoveDown(1)] {
            assert_eq!(state.accepted_move(&message), None, "{open:?}");
            state.update(message);
        }
        state.update(Message::Cancel);
        assert_eq!(state.wanted, order, "{open:?}");
        assert_eq!(state.accepted_move(&Message::MoveDown(1)), Some((1, 2)));
    }
}

#[test]
fn focus_goes_into_a_dialog_only_when_it_opens() {
    let mut state = three();
    let was = state.dialog_open();
    state.update(Message::Review);
    assert!(state.dialog_opened(was));
    assert!(!state.dialog_opened(state.dialog_open()), "already open");
    state.update(Message::Cancel);
    assert!(!state.dialog_opened(true), "closed");
}

#[test]
fn an_open_dialog_ignores_every_editor_message() {
    let editor = [
        Message::Reload,
        Message::Input("x".into()),
        Message::Add,
        Message::Remove(0),
        Message::PutBack(0),
        Message::Drag(1),
        Message::DragOver(0),
        Message::Drop,
        Message::Fix(list(&["fixed"])),
        Message::Restore(list(&["other"])),
        Message::Discard,
        Message::Review,
        Message::Delete(list(&["backup"])),
        Message::DeleteOlder,
        Message::MoveUp(1),
        Message::MoveDown(0),
    ];
    let dialogs = [
        Message::Review,
        Message::Restore(list(&["old"])),
        Message::Delete(list(&["first"])),
    ];
    for open in dialogs {
        for message in &editor {
            let mut state = state();
            add(&mut state, "nomodeset");
            add(&mut state, "quiet"); // Leaves a notice behind.
            state.update(Message::Input("deb".into()));
            state.update(open.clone());
            let before = format!("{state:?}");
            assert_eq!(state.update(message.clone()), None);
            assert_eq!(format!("{state:?}"), before, "{open:?} then {message:?}");
        }
    }
}

#[test]
fn restore_then_remove_then_cancel_keeps_the_draft() {
    let mut state = state();
    state.update(Message::Restore(list(&["old"])));
    state.update(Message::Remove(0));
    state.update(Message::Cancel);
    assert_eq!(state.wanted, ["quiet", "splash"]);
}

/// `quiet quiet splash` saved, but only `quiet splash` running: the second copy is active.
fn adjacent() -> State {
    let config = r#"{"default": {"kernel_options": ["quiet", "quiet", "splash"]}}"#;
    let boot = BootOptions::parse(config, "ro quiet splash").unwrap();
    State::new(Ok(boot), Backups::default())
}

fn shown(state: &State) -> Vec<(Option<usize>, Option<usize>)> {
    rows(&state.saved(), &state.wanted, &state.removed)
        .iter()
        .map(|r| (r.saved, r.wanted))
        .collect()
}

#[test]
fn removing_an_adjacent_copy_keeps_which_one_it_was() {
    let mut state = adjacent();
    assert!(!state.boot.as_ref().unwrap().configured[0].active);
    assert!(state.boot.as_ref().unwrap().configured[1].active);
    state.update(Message::Remove(0));
    assert_eq!(
        shown(&state),
        [(Some(0), None), (Some(1), Some(0)), (Some(2), Some(1))]
    );
    state.update(Message::PutBack(0));
    assert!(!state.changed());

    state.update(Message::Remove(1));
    assert_eq!(
        shown(&state),
        [(Some(0), Some(0)), (Some(1), None), (Some(2), Some(1))]
    );
    state.update(Message::PutBack(1));
    assert!(!state.changed());
}

#[test]
fn undoes_both_adjacent_copies_in_any_order() {
    for order in [[0, 1], [1, 0]] {
        let mut state = adjacent();
        state.update(Message::Remove(0));
        state.update(Message::Remove(0));
        assert_eq!(state.wanted, ["splash"]);
        for position in order {
            state.update(Message::PutBack(position));
        }
        assert!(!state.changed(), "undo order {order:?}");
    }
}

#[test]
fn a_removed_copy_typed_back_pairs_with_its_row() {
    let mut state = adjacent();
    state.update(Message::Remove(0));
    state.update(Message::Remove(0));
    add(&mut state, "quiet");
    assert_eq!(state.wanted, ["splash", "quiet"]);
    let rows = shown(&state);
    assert_eq!(rows.iter().filter(|r| r.1.is_none()).count(), 1);
    assert_eq!(rows.iter().filter(|r| r.0.is_none()).count(), 0);
}

#[test]
fn a_dropped_hint_is_forgotten() {
    let mut state = adjacent();
    state.update(Message::Remove(0));
    state.update(Message::Fix(list(&["quiet", "splash"])));
    assert!(state.removed.is_empty());
    state.update(Message::Remove(0));
    state.update(Message::Discard);
    state.update(loaded());
    assert!(state.removed.is_empty());
}
