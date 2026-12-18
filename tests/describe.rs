use kernelstub_ui::describe::describe;

#[test]
fn describes_flags_and_values() {
    for option in [
        "quiet",
        "splash",
        "root=UUID=abc",
        "loglevel=3",
        "mitigations=auto",
    ] {
        assert!(describe(option).is_some(), "{option}");
    }
}

#[test]
fn dashes_and_underscores_are_equivalent() {
    assert!(describe("nvidia-drm.modeset=1").is_some());
    assert_eq!(
        describe("nvidia-drm.modeset=1"),
        describe("nvidia_drm.modeset=1")
    );
}

#[test]
fn the_value_can_change_the_description() {
    assert_ne!(
        describe("nvidia-drm.modeset=1"),
        describe("nvidia-drm.modeset=0")
    );
    assert_ne!(describe("mitigations=off"), describe("mitigations=auto"));
}

#[test]
fn unknown_options_are_not_guessed() {
    for option in ["", "made.up=1", "quiet=1", "quieter"] {
        assert_eq!(describe(option), None, "{option}");
    }
}
