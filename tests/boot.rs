use kernelstub_ui::boot::{BootOptions, Error, saved_options, split};

const CONFIG: &str = r#"{
    "default": {"kernel_options": ["quiet", "splash"]},
    "user": {"kernel_options": ["loglevel=0", "nvidia-drm.modeset=1"]}
}"#;

#[test]
fn sorts_options_by_origin() {
    let cmdline = "initrd=\\EFI\\x\\initrd.img root=UUID=abc ro loglevel=0 nomodeset\n";
    let boot = BootOptions::parse(CONFIG, cmdline).unwrap();

    let configured: Vec<_> = boot
        .configured
        .iter()
        .map(|c| (c.option.as_str(), c.active))
        .collect();
    assert_eq!(
        configured,
        [("loglevel=0", true), ("nvidia-drm.modeset=1", false)]
    );
    assert_eq!(
        boot.system,
        ["initrd=\\EFI\\x\\initrd.img", "root=UUID=abc", "ro"]
    );
    assert_eq!(boot.unsaved, ["nomodeset"]);
}

#[test]
fn restart_is_needed_for_inactive_or_reordered_options() {
    let restart_needed = |cmdline| {
        BootOptions::parse(CONFIG, cmdline)
            .unwrap()
            .restart_needed()
    };
    assert!(restart_needed("ro loglevel=0"));
    assert!(!restart_needed("ro loglevel=0 nvidia-drm.modeset=1"));
    assert!(restart_needed("ro nvidia-drm.modeset=1 loglevel=0"));
}

#[test]
fn user_options_replace_the_defaults() {
    assert_eq!(
        saved_options(CONFIG).unwrap(),
        ["loglevel=0", "nvidia-drm.modeset=1"]
    );
}

#[test]
fn uses_defaults_without_a_user_section() {
    let config = r#"{"default": {"kernel_options": ["quiet"]}}"#;
    assert_eq!(saved_options(config).unwrap(), ["quiet"]);
}

#[test]
fn accepts_the_old_string_format() {
    let config = r#"{"default": {"kernel_options": "quiet  splash"}}"#;
    assert_eq!(saved_options(config).unwrap(), ["quiet", "splash"]);
}

#[test]
fn accepts_an_empty_list() {
    let config = r#"{"default": {"kernel_options": []}}"#;
    assert!(saved_options(config).unwrap().is_empty());
}

#[test]
fn reports_invalid_configuration() {
    for bad in ["{", "{}", r#"{"default": {}}"#] {
        assert!(matches!(saved_options(bad), Err(Error::Parse(_))), "{bad}");
    }
}

#[test]
fn splits_outside_quotes_only() {
    assert_eq!(
        split(r#"a dyndbg="file x +p" b"#),
        ["a", r#"dyndbg="file x +p""#, "b"]
    );
    assert_eq!(split("  a \t b\n"), ["a", "b"]);
    assert!(split("  ").is_empty());
}
