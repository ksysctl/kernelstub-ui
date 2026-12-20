//! These run a shell script in place of kernelstub, inside a temporary folder.

use kernelstub_ui::apply::{
    Kernelstub, Outcome, SHOWN, Saved, check_with, list_entries, list_with,
};
use kernelstub_ui::boot::saved_options;
use std::fs;
use tempfile::TempDir;

/// Saves the options it is given, like kernelstub. `$0` is the configuration.
const SAVE: &str = r#"printf '{"default": {"kernel_options": "%s"}}' "${1#--options=}" > "$0""#;

struct Fixture {
    folder: TempDir,
    stub: Kernelstub,
}

impl Fixture {
    /// Starts with `quiet splash` saved.
    fn new(script: &str) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let config = folder.path().join("configuration");
        fs::write(
            &config,
            r#"{"default": {"kernel_options": ["quiet", "splash"]}}"#,
        )
        .unwrap();
        let command = list(&["sh", "-c", script, config.to_str().unwrap()]);
        let stub = Kernelstub::new(config, folder.path().join("state/backups"), command);
        Self { folder, stub }
    }

    fn outcome(&self, wanted: &[&str]) -> Outcome {
        self.stub.apply(&list(&["quiet", "splash"]), &list(wanted))
    }

    fn apply(&self, wanted: &[&str]) -> Result<(), String> {
        self.outcome(wanted).result
    }

    fn saved(&self) -> Vec<String> {
        let config = fs::read_to_string(self.folder.path().join("configuration")).unwrap();
        saved_options(&config).unwrap()
    }
}

fn list(options: &[&str]) -> Vec<String> {
    options.iter().map(|o| (*o).to_owned()).collect()
}

#[test]
fn saves_in_order_and_backs_up() {
    let test = Fixture::new(SAVE);
    test.apply(&["splash", "nomodeset", "a=1"]).unwrap();
    assert_eq!(test.saved(), ["splash", "nomodeset", "a=1"]);

    let backups = test.stub.backups().newest;
    assert_eq!(backups.len(), 1);
    assert_eq!(backups[0].options, ["quiet", "splash"]);
}

#[test]
fn clears_the_list_by_deleting() {
    let script = r#"[ "$1" = "--delete-options=quiet splash" ] || exit 1
        echo '{"default": {"kernel_options": []}}' > "$0""#;
    let test = Fixture::new(script);
    test.apply(&[]).unwrap();
    assert!(test.saved().is_empty());
}

#[test]
fn notices_when_nothing_was_saved() {
    let error = Fixture::new("exit 0").apply(&["quiet"]).unwrap_err();
    assert!(error.contains("did not save"), "{error}");
}

#[test]
fn does_not_claim_authorization_was_refused() {
    for script in ["exit 126", "exit 127"] {
        let outcome = Fixture::new(script).outcome(&["quiet"]);
        let error = outcome.result.unwrap_err();
        assert!(error.contains("may have been refused"), "{error}");
        assert!(
            error.ends_with("The saved options did not change."),
            "{error}"
        );
        assert_eq!(outcome.saved, Saved::Unchanged);
    }
}

#[test]
fn a_status_of_126_is_a_failure_even_if_the_options_were_saved() {
    let outcome = Fixture::new(&format!("{SAVE}; exit 126")).outcome(&["quiet"]);
    let error = outcome.result.unwrap_err();
    assert!(error.contains("may have been refused"), "{error}");
    assert!(error.contains("The new options were saved, but kernelstub reported a problem"));
    assert!(!error.contains("EFI"), "{error}");
    assert_eq!(outcome.saved, Saved::Requested);
}

#[test]
fn reports_why_kernelstub_failed() {
    let script = "echo first >&2; echo 'disk full' >&2; exit 170";
    let outcome = Fixture::new(script).outcome(&["quiet"]);
    assert_eq!(
        outcome.result.unwrap_err(),
        "kernelstub failed: disk full. The saved options did not change."
    );
    assert_eq!(outcome.saved, Saved::Unchanged);
}

#[test]
fn a_failure_without_a_message_names_the_exit_status() {
    let error = Fixture::new("exit 170").apply(&["quiet"]).unwrap_err();
    assert!(
        error.starts_with("kernelstub failed with exit status 170."),
        "{error}"
    );
}

#[test]
fn a_failure_after_saving_is_still_a_failure() {
    let outcome = Fixture::new(&format!("{SAVE}; echo oops >&2; exit 170")).outcome(&["quiet"]);
    let error = outcome.result.unwrap_err();
    assert!(error.contains("kernelstub failed: oops."), "{error}");
    assert!(error.contains("The new options were saved, but kernelstub reported a problem"));
    assert_eq!(outcome.saved, Saved::Requested);
}

#[test]
fn reports_unexpected_options() {
    let script = r#"echo '{"default": {"kernel_options": ["other"]}}' > "$0"; exit 170"#;
    let outcome = Fixture::new(script).outcome(&["quiet"]);
    let error = outcome.result.unwrap_err();
    assert!(error.contains("different from both"), "{error}");
    assert_eq!(outcome.saved, Saved::Different);
}

#[test]
fn reports_a_configuration_that_cannot_be_checked() {
    for script in ["echo broken > \"$0\"; exit 170", "rm \"$0\"; exit 0"] {
        let outcome = Fixture::new(script).outcome(&["quiet"]);
        let error = outcome.result.unwrap_err();
        assert!(
            error.ends_with("The saved options could not be checked."),
            "{error}"
        );
        assert_eq!(outcome.saved, Saved::Unknown);
    }
}

#[test]
fn success_without_saving_says_nothing_changed() {
    let outcome = Fixture::new("exit 0").outcome(&["quiet"]);
    assert!(
        outcome
            .result
            .unwrap_err()
            .ends_with("The saved options did not change.")
    );
    assert_eq!(outcome.saved, Saved::Unchanged);
}

#[test]
fn an_unchanged_request_counts_as_unchanged_not_requested() {
    let outcome = Fixture::new("exit 170").outcome(&["quiet", "splash"]);
    assert!(outcome.result.is_err());
    assert_eq!(outcome.saved, Saved::Unchanged);
}

#[test]
fn a_command_that_cannot_start_changes_nothing() {
    let folder = tempfile::tempdir().unwrap();
    let config = folder.path().join("configuration");
    fs::write(&config, r#"{"default": {"kernel_options": ["quiet"]}}"#).unwrap();
    let missing = folder.path().join("missing");
    let stub = Kernelstub::new(
        config,
        folder.path().join("backups"),
        vec![missing.display().to_string()],
    );
    let outcome = stub.apply(&list(&["quiet"]), &list(&[]));
    assert!(outcome.result.unwrap_err().starts_with("Could not run"));
    assert_eq!(outcome.saved, Saved::Unchanged);
}

#[test]
fn stops_if_the_configuration_changed() {
    let test = Fixture::new(SAVE);
    let outcome = test.stub.apply(&list(&["other"]), &list(&["quiet"]));
    assert!(outcome.result.is_err());
    assert_eq!(outcome.saved, Saved::Different);
    assert_eq!(test.saved(), ["quiet", "splash"]);
    assert!(test.stub.backups().is_empty());
}

#[test]
fn stops_if_the_backup_fails() {
    let test = Fixture::new(SAVE);
    fs::write(test.folder.path().join("state"), "in the way").unwrap();
    let error = test.apply(&["quiet"]).unwrap_err();
    assert!(error.contains("nothing was changed"), "{error}");
    assert_eq!(test.saved(), ["quiet", "splash"]);
}

#[test]
fn lists_backups_newest_first_and_skips_broken_ones() {
    let test = Fixture::new(SAVE);
    let backups = test.folder.path().join("state/backups");
    fs::create_dir_all(&backups).unwrap();
    for (name, content) in [
        (
            "2026-01-01.json",
            r#"{"default": {"kernel_options": ["old"]}}"#,
        ),
        (
            "2026-02-01.json",
            r#"{"default": {"kernel_options": ["new"]}}"#,
        ),
        ("2026-03-01.json", "broken"),
        ("notes.txt", "not a backup"),
    ] {
        fs::write(backups.join(name), content).unwrap();
    }
    let names: Vec<_> = test
        .stub
        .backups()
        .newest
        .into_iter()
        .map(|b| b.name)
        .collect();
    assert_eq!(names, ["2026-02-01", "2026-01-01"]);
}

#[test]
fn keeps_what_kernelstub_printed_even_on_failure() {
    for (script, worked) in [
        ("echo step >&2; exit 1", false),
        (&format!("echo step >&2; {SAVE}"), true),
    ] {
        let test = Fixture::new(script);
        let outcome = test
            .stub
            .apply(&list(&["quiet", "splash"]), &list(&["quiet"]));
        assert_eq!(outcome.result.is_ok(), worked);
        let status = if worked { "" } else { "Exit status: 1\n" };
        assert_eq!(outcome.log, format!("step\n{status}"));
    }
}

#[test]
fn asks_kernelstub_to_print_every_step() {
    let script = format!(r#"[ "$2" = "-vv" ] || exit 1; {SAVE}"#);
    Fixture::new(&script).apply(&["quiet"]).unwrap();
}

#[test]
fn the_plan_shows_the_exact_command() {
    let command = list(&["pkexec", "kernelstub"]);
    let stub = Kernelstub::new("/config".into(), "/backups".into(), command);
    let plan = |wanted: &[&str]| stub.plan(&list(&["quiet", "splash"]), &list(wanted));

    assert_eq!(plan(&["quiet"])[0], "Back up /config to /backups");
    assert_eq!(
        plan(&["quiet"])[1],
        "Run: pkexec kernelstub --options=quiet -vv"
    );
    assert_eq!(
        plan(&["quiet", "a=1"])[1],
        "Run: pkexec kernelstub '--options=quiet a=1' -vv"
    );
    assert_eq!(
        plan(&[])[1],
        "Run: pkexec kernelstub '--delete-options=quiet splash' -vv"
    );
}

#[test]
fn deletes_only_the_named_backups() {
    let test = Fixture::new(SAVE);
    let backups = test.folder.path().join("state/backups");
    fs::create_dir_all(&backups).unwrap();
    for name in ["a.json", "b.json", "c.json"] {
        fs::write(backups.join(name), r#"{"default": {"kernel_options": []}}"#).unwrap();
    }
    let (left, result) = test.stub.delete_backups(&list(&["a", "c", "already gone"]));
    result.unwrap();
    assert_eq!(left.newest.len(), 1);
    assert_eq!(left.newest[0].name, "b");
    assert_eq!(test.saved(), ["quiet", "splash"]);
}

fn backup_folder(test: &Fixture) -> std::path::PathBuf {
    let backups = test.folder.path().join("state/backups");
    fs::create_dir_all(&backups).unwrap();
    backups
}

#[test]
fn rejects_the_whole_batch_if_one_name_is_not_plain() {
    let test = Fixture::new(SAVE);
    let backups = backup_folder(&test);
    fs::write(
        backups.join("a.json"),
        r#"{"default": {"kernel_options": []}}"#,
    )
    .unwrap();
    fs::write(test.folder.path().join("outside.json"), "keep").unwrap();
    for bad in ["", ".", "..", "../../outside", "/etc/x", "a/b", "x\0y"] {
        let (left, result) = test.stub.delete_backups(&list(&["a", bad]));
        let error = result.unwrap_err();
        assert!(error.contains("nothing was deleted"), "{bad:?}: {error}");
        assert_eq!(left.newest.len(), 1, "{bad:?}");
    }
    assert!(test.folder.path().join("outside.json").exists());
    assert!(backups.join("a.json").exists());
}

#[test]
fn reports_what_could_not_be_deleted_and_deletes_the_rest() {
    let test = Fixture::new(SAVE);
    let backups = backup_folder(&test);
    fs::create_dir(backups.join("dir.json")).unwrap();
    fs::write(
        backups.join("b.json"),
        r#"{"default": {"kernel_options": []}}"#,
    )
    .unwrap();
    let (left, result) = test.stub.delete_backups(&list(&["dir", "b"]));
    assert!(result.unwrap_err().contains("dir"));
    assert!(left.is_empty());
    assert!(!backups.join("b.json").exists());
    assert!(backups.join("dir.json").is_dir());
}

#[test]
fn listing_skips_links_and_folders() {
    let test = Fixture::new(SAVE);
    let backups = backup_folder(&test);
    let real = test.folder.path().join("real.json");
    fs::write(&real, r#"{"default": {"kernel_options": []}}"#).unwrap();
    std::os::unix::fs::symlink(&real, backups.join("link.json")).unwrap();
    fs::create_dir(backups.join("folder.json")).unwrap();
    fs::write(
        backups.join("ok.json"),
        r#"{"default": {"kernel_options": []}}"#,
    )
    .unwrap();
    let names: Vec<_> = test
        .stub
        .backups()
        .newest
        .into_iter()
        .map(|b| b.name)
        .collect();
    assert_eq!(names, ["ok"]);

    // Deleting a link removes the link, not what it points to.
    let (_, result) = test.stub.delete_backups(&list(&["link"]));
    result.unwrap();
    assert!(real.exists());
    assert!(!backups.join("link.json").exists());
}

#[test]
fn new_backups_are_private_and_old_folders_are_left_alone() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &std::path::Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let test = Fixture::new(SAVE);
    test.apply(&["quiet"]).unwrap();
    let backups = test.folder.path().join("state/backups");
    assert_eq!(mode(&backups), 0o700);
    let file = fs::read_dir(&backups)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    assert_eq!(mode(&file), 0o600);

    let other = Fixture::new(SAVE);
    let existing = backup_folder(&other);
    fs::set_permissions(&existing, fs::Permissions::from_mode(0o755)).unwrap();
    other.apply(&["quiet"]).unwrap();
    assert_eq!(mode(&existing), 0o755);
}

#[test]
fn the_real_command_uses_absolute_paths() {
    let plan = Kernelstub::system()
        .unwrap()
        .plan(&list(&["quiet"]), &list(&["quiet", "a=1"]));
    assert_eq!(
        plan[1],
        "Run: /usr/bin/pkexec /usr/bin/kernelstub '--options=quiet a=1' -vv"
    );
}

#[test]
fn rejects_an_invalid_list_before_any_backup_or_command() {
    let ran = r#"touch "$0.ran"; "#;
    for bad in [
        &["root=x"][..],
        &["initrd=x"],
        &["ro"],
        &["a=\"b\""],
        &["quiet", "splash", "quiet"],
    ] {
        let test = Fixture::new(&format!("{ran}{SAVE}"));
        let outcome = test.outcome(bad);
        assert!(outcome.result.is_err(), "{bad:?}");
        assert_eq!(outcome.saved, Saved::Unchanged);
        assert_eq!(test.saved(), ["quiet", "splash"]);
        assert!(test.stub.backups().is_empty());
        assert!(!test.folder.path().join("state").exists());
        assert!(!test.folder.path().join("configuration.ran").exists());
    }
}

#[test]
fn applies_a_valid_list() {
    let test = Fixture::new(SAVE);
    test.apply(&["splash", "nomodeset"]).unwrap();
    assert_eq!(test.saved(), ["splash", "nomodeset"]);
}

fn valid(i: usize) -> String {
    format!(r#"{{"default": {{"kernel_options": ["opt{i}"]}}}}"#)
}

#[test]
fn a_missing_folder_is_empty_without_a_problem() {
    let test = Fixture::new(SAVE);
    let backups = test.stub.backups();
    assert!(backups.is_empty());
    assert_eq!(backups.problem, None);
}

#[test]
fn an_unreadable_folder_is_reported() {
    let test = Fixture::new(SAVE);
    // A file where the folder should be cannot be listed.
    let path = test.folder.path().join("file");
    fs::write(&path, "x").unwrap();
    let backups = list_with(&path, |_| unreachable!());
    assert!(backups.problem.unwrap().contains("Could not read"));
    assert!(backups.newest.is_empty());
}

#[test]
fn only_five_of_a_thousand_backups_are_read_at_first() {
    let test = Fixture::new(SAVE);
    let folder = backup_folder(&test);
    for i in 0..1000 {
        fs::write(folder.join(format!("{i:04}.json")), valid(i)).unwrap();
    }
    let mut reads = 0;
    let backups = list_with(&folder, |path| {
        reads += 1;
        fs::read_to_string(path)
    });
    assert_eq!(reads, SHOWN);
    assert_eq!(backups.newest.len(), SHOWN);
    assert_eq!(backups.newest[0].name, "0999");
    assert_eq!(backups.older.len(), 995);
    assert_eq!(backups.older[0], "0994");
    assert!(backups.skipped.is_empty());
}

#[test]
fn broken_newer_backups_are_skipped_and_reading_goes_on() {
    let test = Fixture::new(SAVE);
    let folder = backup_folder(&test);
    for i in 0..8 {
        let content = if i >= 6 { "broken".into() } else { valid(i) };
        fs::write(folder.join(format!("{i}.json")), content).unwrap();
    }
    let backups = test.stub.backups();
    assert_eq!(backups.skipped, ["7", "6"]);
    let names: Vec<_> = backups.newest.iter().map(|b| &b.name[..]).collect();
    assert_eq!(names, ["5", "4", "3", "2", "1"]);
    assert_eq!(backups.older, ["0"]);
}

#[test]
fn permission_errors_are_skipped_not_hidden() {
    let test = Fixture::new(SAVE);
    let folder = backup_folder(&test);
    for name in ["a", "b", "c"] {
        fs::write(folder.join(format!("{name}.json")), valid(1)).unwrap();
    }
    let deny = |path: &std::path::Path| {
        if path.ends_with("b.json") {
            Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
        } else {
            fs::read_to_string(path)
        }
    };
    let backups = list_with(&folder, deny);
    assert_eq!(backups.skipped, ["b"]);
    assert_eq!(backups.newest.len(), 2);

    let names = list(&["a", "b", "c", "../x"]);
    let (ok, skipped) = check_with(&folder, &names, deny);
    assert_eq!(ok, ["a", "c"]);
    assert_eq!(skipped, ["b", "../x"]);
}

#[test]
fn deleting_returns_the_lazy_listing() {
    let test = Fixture::new(SAVE);
    let folder = backup_folder(&test);
    for i in 0..8 {
        fs::write(folder.join(format!("{i}.json")), valid(i)).unwrap();
    }
    let (left, result) = test.stub.delete_backups(&list(&["0", "1", "2"]));
    result.unwrap();
    assert_eq!(left.newest.len(), SHOWN);
    assert!(left.older.is_empty());
}

/// Runs the check in a thread so a backup that blocks it fails the test instead of hanging.
fn checked(test: &Fixture, names: &[&str]) -> (Vec<String>, Vec<String>) {
    let stub = test.stub.clone();
    let names = list(names);
    let (send, receive) = std::sync::mpsc::channel();
    std::thread::spawn(move || send.send(stub.check_backups(&names)));
    receive
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("the check blocked")
}

#[test]
fn backups_replaced_after_listing_are_skipped_by_the_check() {
    let test = Fixture::new(SAVE);
    let folder = backup_folder(&test);
    let real = test.folder.path().join("real.json");
    fs::write(&real, valid(1)).unwrap();
    for name in ["link", "fifo", "ok"] {
        fs::write(folder.join(format!("{name}.json")), valid(1)).unwrap();
    }
    fs::write(folder.join("dir.json"), valid(1)).unwrap();
    // Listed as plain files, then replaced.
    for name in ["link", "fifo", "dir"] {
        fs::remove_file(folder.join(format!("{name}.json"))).unwrap();
    }
    std::os::unix::fs::symlink(&real, folder.join("link.json")).unwrap();
    let fifo = std::process::Command::new("mkfifo")
        .arg(folder.join("fifo.json"))
        .status()
        .unwrap();
    assert!(fifo.success());
    fs::create_dir(folder.join("dir.json")).unwrap();

    let (ok, skipped) = checked(&test, &["dir", "fifo", "link", "ok"]);
    assert_eq!(ok, ["ok"]);
    assert_eq!(skipped, ["dir", "fifo", "link"]);
}

#[test]
fn a_listing_keeps_what_it_found_when_the_folder_fails_midway() {
    let test = Fixture::new(SAVE);
    let folder = backup_folder(&test);
    fs::write(folder.join("a.json"), valid(1)).unwrap();
    let entries = fs::read_dir(&folder)
        .unwrap()
        .chain([Err(std::io::Error::other("boom"))]);
    let backups = list_entries(&folder, entries, |path| fs::read_to_string(path));
    assert_eq!(backups.newest.len(), 1);
    assert!(backups.problem.as_deref().unwrap().contains("boom"));
    assert!(!backups.is_empty());
}
