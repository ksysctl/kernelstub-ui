//! Tests the window's behaviour without opening it. Nothing here runs kernelstub.

use kernelstub_ui::app::{Message, Request, State};
use kernelstub_ui::boot::BootOptions;

/// Starts with `quiet splash` saved.
fn state() -> State {
    let config = r#"{"default": {"kernel_options": ["quiet", "splash"]}}"#;
    let boot = BootOptions::parse(config, "ro quiet splash").unwrap();
    State::new(Ok(boot), Vec::new())
}

fn add(state: &mut State, input: &str) {
    state.update(Message::Input(input.into()));
    state.update(Message::Add);
}

fn list(options: &[&str]) -> Vec<String> {
    options.iter().map(|o| (*o).to_owned()).collect()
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
    state.update(Message::Remove("quiet".into()));
    assert_eq!(state.wanted, ["splash"]);
    state.update(Message::PutBack("quiet".into()));
    assert!(!state.changed());
}

#[test]
fn restoring_a_backup_asks_for_review_first() {
    let mut state = state();
    assert_eq!(state.update(Message::Restore(list(&["old"]))), None);
    assert_eq!(state.wanted, ["old"]);
    assert!(state.reviewing);
    assert!(!state.applying);
}

#[test]
fn restoring_an_identical_backup_does_nothing() {
    let mut state = state();
    state.update(Message::Restore(list(&["quiet", "splash"])));
    assert!(!state.reviewing);
    assert!(state.notice.is_some());
}

#[test]
fn cancelling_keeps_the_changes() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Review);
    state.update(Message::Cancel);
    assert!(!state.reviewing);
    assert!(state.changed());
}

#[test]
fn only_apply_requests_a_change() {
    let mut state = state();
    add(&mut state, "nomodeset");
    assert_eq!(state.update(Message::Review), None);
    let request = Request {
        saved: list(&["quiet", "splash"]),
        wanted: list(&["quiet", "splash", "nomodeset"]),
    };
    assert_eq!(state.update(Message::Apply), Some(request));
    assert!(state.applying);
}

#[test]
fn ignores_input_while_applying() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Apply);
    assert_eq!(state.update(Message::Apply), None);
    state.update(Message::Remove("quiet".into()));
    assert_eq!(state.wanted, ["quiet", "splash", "nomodeset"]);
}

#[test]
fn a_failed_change_can_be_tried_again() {
    let mut state = state();
    add(&mut state, "nomodeset");
    state.update(Message::Apply);
    state.update(Message::Applied(Err("Not authorized.".into())));
    assert!(!state.applying);
    assert!(state.changed());
    assert_eq!(state.notice.as_deref(), Some("Not authorized."));
}
