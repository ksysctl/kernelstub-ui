use kernelstub_ui::edit::{Changes, check_new, put_back};

fn list(options: &[&str]) -> Vec<String> {
    options.iter().map(|o| (*o).to_owned()).collect()
}

fn warnings(saved: &[&str], wanted: &[&str]) -> Vec<String> {
    Changes::between(&list(saved), &list(wanted)).warnings
}

#[test]
fn finds_added_and_removed() {
    let changes = Changes::between(&list(&["a", "b"]), &list(&["b", "c"]));
    assert_eq!(changes.added, ["c"]);
    assert_eq!(changes.removed, ["a"]);
    assert!(changes.warnings.is_empty());
}

#[test]
fn finds_nothing_when_unchanged() {
    let options = list(&["init=/bin/sh", "quiet"]);
    assert_eq!(Changes::between(&options, &options), Changes::default());
}

#[test]
fn warns_about_options_set_twice() {
    assert_eq!(
        warnings(&["loglevel=0"], &["loglevel=0", "loglevel=3"]).len(),
        1
    );
    assert_eq!(warnings(&["a-b=1"], &["a-b=1", "a_b=2"]).len(), 1);
    assert!(warnings(&["loglevel=0"], &["loglevel=3"]).is_empty());
    assert!(warnings(&[], &["console=tty0", "console=ttyS0"]).is_empty());
}

#[test]
fn warns_about_risky_additions() {
    for option in [
        "init=/bin/sh",
        "rdinit=/x",
        "systemd.unit=x.target",
        "mitigations=off",
    ] {
        assert_eq!(warnings(&[], &[option]).len(), 1, "{option}");
    }
}

#[test]
fn warns_when_nvidia_modeset_is_removed() {
    assert_eq!(warnings(&["nvidia-drm.modeset=1"], &[]).len(), 1);
    assert!(warnings(&["nvidia-drm.modeset=1"], &["nvidia_drm.modeset=1"]).is_empty());
}

#[test]
fn rejects_unsafe_options() {
    for bad in [
        "",
        "root=/dev/sda1",
        "initrd=x",
        "ro",
        "quiet",
        "-x",
        "=1",
        "a=\"b\"",
        "a b",
        "a\u{7}",
        "é",
    ] {
        assert!(check_new(bad, &list(&["quiet"])).is_err(), "{bad:?}");
    }
}

#[test]
fn accepts_ordinary_options() {
    for good in [
        "nomodeset",
        "loglevel=3",
        "resume=UUID=a-b",
        "rootwait",
        "pci=noaer,nomsi",
    ] {
        assert!(check_new(good, &list(&["quiet"])).is_ok(), "{good}");
    }
}

#[test]
fn puts_options_back_in_place() {
    let wanted = put_back("b", &list(&["a", "b", "c"]), &list(&["a", "new"]));
    assert_eq!(wanted, ["a", "b", "new"]);
}
