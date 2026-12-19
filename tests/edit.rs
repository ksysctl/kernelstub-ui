use kernelstub_ui::edit::{Changes, check_list, check_new, conflicts, put_back, rows};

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
    let wanted = put_back(1, &list(&["a", "b", "c"]), &list(&["a", "new"]), &[1]);
    assert_eq!(wanted, ["a", "b", "new"]);
}

#[test]
fn puts_options_back_without_losing_a_new_order() {
    let wanted = put_back(1, &list(&["a", "b", "c"]), &list(&["c", "a"]), &[1]);
    assert_eq!(wanted, ["c", "a", "b"]);
}

#[test]
fn notices_a_new_order() {
    let reordered =
        |saved: &[&str], wanted: &[&str]| Changes::between(&list(saved), &list(wanted)).reordered;
    assert!(reordered(&["a", "b"], &["b", "a"]));
    assert!(!reordered(&["a", "b", "c"], &["new", "a", "c"]));
}

/// The options after each suggested fix. Every conflict must have one.
fn fixes(options: &[&str]) -> Vec<String> {
    conflicts(&list(options))
        .into_iter()
        .map(|c| c.fix.expect("a fix").options.join(" "))
        .collect()
}

#[test]
fn fixes_options_that_defeat_quiet() {
    for status in [
        "systemd.show_status",
        "systemd.show_status=true",
        "systemd.show-status=1",
    ] {
        assert_eq!(fixes(&[status, "quiet"]), ["quiet"]);
    }
    assert_eq!(fixes(&["quiet", "debug"]), ["quiet"]);
    assert_eq!(
        fixes(&["loglevel=0", "a", "quiet", "b"]),
        ["a quiet loglevel=0 b"]
    );
}

#[test]
fn fixes_options_where_only_the_last_counts() {
    assert_eq!(fixes(&["loglevel=3", "a", "loglevel=0"]), ["a loglevel=0"]);
    assert_eq!(fixes(&["resume=x", "resume=x"]), ["resume=x"]);
}

#[test]
fn keeping_the_last_value_leaves_other_options_alone() {
    assert_eq!(
        fixes(&["loglevel=3", "splash", "splash", "loglevel=3"]),
        ["splash splash loglevel=3"]
    );
}

#[test]
fn removing_one_duplicate_is_not_a_reorder() {
    let changes = Changes::between(
        &list(&["quiet", "quiet", "splash"]),
        &list(&["quiet", "splash"]),
    );
    assert_eq!(changes.removed, ["quiet"]);
    assert!(changes.added.is_empty());
    assert!(!changes.reordered);
    let changes = Changes::between(
        &list(&["quiet", "splash", "quiet"]),
        &list(&["splash", "quiet"]),
    );
    assert_eq!(changes.removed, ["quiet"]);
    assert!(!changes.reordered);
}

#[test]
fn a_duplicate_moved_past_others_is_a_reorder() {
    let changes = Changes::between(&list(&["a", "b", "a"]), &list(&["b", "a", "a"]));
    assert!(changes.reordered);
    assert!(changes.added.is_empty() && changes.removed.is_empty());
}

#[test]
fn puts_back_the_chosen_duplicate() {
    let saved = list(&["quiet", "splash", "quiet"]);
    assert_eq!(
        put_back(2, &saved, &list(&["quiet", "splash"]), &[2]),
        saved
    );
    assert_eq!(
        put_back(0, &saved, &list(&["splash", "quiet"]), &[0]),
        saved
    );
    // Not a removed option, or out of range.
    assert_eq!(put_back(1, &saved, &saved, &[]), saved);
    assert_eq!(put_back(9, &saved, &saved, &[]), saved);
}

#[test]
fn rows_show_the_removed_duplicate() {
    let saved = list(&["quiet", "splash", "quiet"]);
    let rows = rows(&saved, &list(&["splash", "quiet"]), &[0]);
    let shown: Vec<_> = rows.iter().map(|r| (r.saved, r.wanted)).collect();
    assert_eq!(
        shown,
        [(Some(0), None), (Some(1), Some(0)), (Some(2), Some(1))]
    );
}

#[test]
fn fixing_every_conflict_leaves_none() {
    let mut options = list(&[
        "loglevel=0",
        "systemd.show_status=false",
        "systemd.show_status=true",
        "debug",
        "loglevel=3",
        "quiet",
    ]);
    while let Some(conflict) = conflicts(&options).into_iter().next() {
        options = conflict.fix.unwrap().options;
    }
    assert_eq!(options, ["quiet", "loglevel=3"]);
}

#[test]
fn does_not_guess_which_graphics_option_to_keep() {
    let found = conflicts(&list(&["nomodeset", "nvidia-drm.modeset=1"]));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].fix, None);
}

#[test]
fn finds_no_conflict_in_options_that_work_together() {
    for options in [
        &["quiet", "loglevel=0", "splash"][..],
        &["loglevel=4", "quiet"],
        &["quiet", "systemd.show_status=false"],
        &["quiet", "systemd.show_status=auto"],
        &["systemd.show_status=true", "loglevel=7"],
        &["nomodeset", "nvidia-drm.modeset=0"],
        &["console=tty0", "console=ttyS0"],
    ] {
        assert_eq!(conflicts(&list(options)), [], "{options:?}");
    }
}

#[test]
fn review_warns_about_conflicts() {
    assert_eq!(
        warnings(
            &["systemd.show_status=true"],
            &["systemd.show_status=true", "quiet"]
        )
        .len(),
        1
    );
}

#[test]
fn rejects_new_bad_options_in_a_list() {
    for bad in ["root=x", "initrd=x", "ro", "a=\"b\"", "-x"] {
        let wanted = list(&["quiet", bad]);
        let error = check_list(&list(&["quiet"]), &wanted).unwrap_err();
        assert!(error.contains(bad), "{error}");
    }
}

#[test]
fn rejects_an_extra_copy_in_a_list() {
    let saved = list(&["quiet", "splash"]);
    let error = check_list(&saved, &list(&["quiet", "splash", "quiet"])).unwrap_err();
    assert_eq!(error, "quiet is already in the list.");
    assert!(check_list(&saved, &list(&["nomodeset", "nomodeset"])).is_err());
}

#[test]
fn keeps_unchanged_legacy_options_in_a_list() {
    let saved = list(&["root=old", "ro", "quiet", "quiet"]);
    assert!(check_list(&saved, &saved).is_ok());
    assert!(check_list(&saved, &list(&["quiet", "ro", "quiet", "root=old"])).is_ok());
    assert!(check_list(&saved, &list(&["quiet"])).is_ok());
    assert!(check_list(&saved, &list(&["root=new"])).is_err());
}

#[test]
fn accepts_a_valid_list_and_distinct_values_of_a_key() {
    let saved = list(&["quiet"]);
    assert!(check_list(&saved, &list(&["splash", "loglevel=3", "loglevel=4"])).is_ok());
}

#[test]
fn the_hint_picks_which_adjacent_copy_is_removed() {
    let saved = list(&["quiet", "quiet", "splash"]);
    let wanted = list(&["quiet", "splash"]);
    let at = |removed: &[usize]| -> Vec<_> {
        rows(&saved, &wanted, removed)
            .iter()
            .map(|r| (r.saved, r.wanted))
            .collect()
    };
    assert_eq!(at(&[0])[0], (Some(0), None));
    assert_eq!(at(&[1])[1], (Some(1), None));
    assert_eq!(put_back(0, &saved, &wanted, &[0]), saved);
    assert_eq!(put_back(1, &saved, &wanted, &[1]), saved);
}

#[test]
fn a_wrong_hint_never_hides_or_invents_an_option() {
    let saved = list(&["quiet", "quiet", "splash"]);
    // Both copies listed but one is wanted: it still pairs.
    let all = rows(&saved, &list(&["quiet", "splash"]), &[0, 1, 2, 9]);
    assert_eq!(all.len(), 3);
    assert_eq!(all.iter().filter(|r| r.wanted.is_some()).count(), 2);
    // Listed but nothing was removed.
    let none = rows(&saved, &saved, &[0, 1]);
    assert!(none.iter().all(|r| r.wanted.is_some()));
}
