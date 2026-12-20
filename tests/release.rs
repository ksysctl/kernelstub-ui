//! Runs `scripts/check-version.sh` and `scripts/package.sh` on fixtures, with a fake release binary.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use kernelstub_ui::VERSION;
use tempfile::TempDir;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn script(name: &str) -> PathBuf {
    Path::new(ROOT).join("scripts").join(name)
}

/// A project folder with the files the version check reads, all at `VERSION`.
fn fixture(readme: &str, changelog: &str, metainfo: &str, lock: &str) -> TempDir {
    let dir = TempDir::new().unwrap();
    let write = |name: &str, text: String| {
        let path = dir.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    };
    write(
        "Cargo.toml",
        format!("[package]\nname = \"kernelstub-ui\"\nversion = \"{VERSION}\"\n"),
    );
    write("README.md", format!("Latest version: **{readme}** (x)\n"));
    write(
        "CHANGELOG.md",
        format!("## [Unreleased]\n\n## [{changelog}] - 2026-01-01\n"),
    );
    write(
        "resources/a.metainfo.xml",
        format!("<release version=\"{metainfo}\" date=\"x\"/>\n"),
    );
    write(
        "Cargo.lock",
        format!(
            "[[package]]\nname = \"other\"\nversion = \"9.9.9\"\n\n[[package]]\nname = \"kernelstub-ui\"\nversion = \"{lock}\"\n"
        ),
    );
    dir
}

fn good() -> TempDir {
    fixture(VERSION, VERSION, VERSION, VERSION)
}

fn check(root: &Path, tag: Option<&str>) -> Output {
    let mut cmd = Command::new("sh");
    cmd.arg(script("check-version.sh")).env("KSUI_ROOT", root);
    cmd.args(tag).output().unwrap()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn matching_versions_pass_with_and_without_a_tag() {
    let dir = good();
    assert!(check(dir.path(), None).status.success());
    assert!(
        check(dir.path(), Some(&format!("v{VERSION}")))
            .status
            .success()
    );
}

#[test]
fn each_mismatched_file_is_named() {
    for (readme, changelog, metainfo, lock, name) in [
        ("0.0.9", VERSION, VERSION, VERSION, "README.md"),
        (VERSION, "0.0.9", VERSION, VERSION, "CHANGELOG.md"),
        (VERSION, VERSION, "0.0.9", VERSION, "metainfo"),
        (VERSION, VERSION, VERSION, "0.0.9", "Cargo.lock"),
    ] {
        let dir = fixture(readme, changelog, metainfo, lock);
        let out = check(dir.path(), None);
        assert!(!out.status.success(), "{name}");
        assert!(stderr(&out).contains(name), "{name}: {}", stderr(&out));
    }
}

#[test]
fn the_tag_must_be_exactly_v_version() {
    let dir = good();
    for tag in [
        VERSION.to_string(),
        format!("v{VERSION}1"),
        "v9.9.9".to_string(),
        format!("{VERSION}-rc1"),
    ] {
        let out = check(dir.path(), Some(&tag));
        assert!(!out.status.success(), "{tag}");
        assert!(stderr(&out).contains("tag"), "{tag}");
    }
}

#[test]
fn the_real_project_is_consistent() {
    assert!(
        check(Path::new(ROOT), Some(&format!("v{VERSION}")))
            .status
            .success()
    );
}

/// A build folder holding a fake `release/kernelstub-ui` shell script.
fn fake_build() -> TempDir {
    let dir = TempDir::new().unwrap();
    let bin = dir.path().join("release/kernelstub-ui");
    fs::create_dir_all(bin.parent().unwrap()).unwrap();
    fs::write(&bin, "#!/bin/sh\nexit 0\n").unwrap();
    fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();
    dir
}

fn package(root: &Path, target: &Path, out: &Path) -> Output {
    Command::new("sh")
        .arg(script("package.sh"))
        .arg(out)
        .env("KSUI_ROOT", root)
        .env("CARGO_TARGET_DIR", target)
        .env("SOURCE_DATE_EPOCH", "1700000000")
        .output()
        .unwrap()
}

fn archive(out: &Path) -> PathBuf {
    let mut found: Vec<_> = fs::read_dir(out)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.to_string_lossy().ends_with("-linux.tar.gz"))
        .collect();
    assert_eq!(found.len(), 1);
    found.remove(0)
}

fn extract(archive: &Path) -> TempDir {
    let dir = TempDir::new().unwrap();
    let status = Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(dir.path())
        .status()
        .unwrap();
    assert!(status.success());
    dir
}

#[test]
fn the_package_has_every_file_with_the_right_modes() {
    let (build, out) = (fake_build(), TempDir::new().unwrap());
    let done = package(Path::new(ROOT), build.path(), out.path());
    assert!(done.status.success(), "{}", stderr(&done));

    let archive = archive(out.path());
    let name = archive.file_name().unwrap().to_string_lossy().into_owned();
    assert!(
        name.starts_with(&format!("kernelstub-ui-{VERSION}-")),
        "{name}"
    );

    let top = extract(&archive);
    let root = top.path().join(name.trim_end_matches(".tar.gz"));
    let mode = |p: &str| fs::metadata(root.join(p)).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode("usr/bin/kernelstub-ui"), 0o755);
    for p in [
        "usr/share/applications/io.github.ksysctl.KernelstubUi.desktop",
        "usr/share/metainfo/io.github.ksysctl.KernelstubUi.metainfo.xml",
        "usr/share/icons/hicolor/scalable/apps/io.github.ksysctl.KernelstubUi.svg",
    ] {
        assert_eq!(mode(p), 0o644, "{p}");
    }
    let license = root.join("usr/share/licenses/kernelstub-ui/LICENSE");
    assert_eq!(
        fs::read(license).unwrap(),
        fs::read(Path::new(ROOT).join("LICENSE")).unwrap()
    );
}

#[test]
fn the_checksum_file_is_accepted_by_sha256sum() {
    let (build, out) = (fake_build(), TempDir::new().unwrap());
    assert!(
        package(Path::new(ROOT), build.path(), out.path())
            .status
            .success()
    );
    let ok = Command::new("sha256sum")
        .arg("-c")
        .arg(format!(
            "{}.sha256",
            archive(out.path()).file_name().unwrap().to_string_lossy()
        ))
        .current_dir(out.path())
        .status()
        .unwrap();
    assert!(ok.success());

    // A changed archive no longer matches.
    let tar = archive(out.path());
    let mut bytes = fs::read(&tar).unwrap();
    bytes.push(0);
    fs::write(&tar, bytes).unwrap();
    let bad = Command::new("sha256sum")
        .arg("-c")
        .arg(format!(
            "{}.sha256",
            tar.file_name().unwrap().to_string_lossy()
        ))
        .current_dir(out.path())
        .output()
        .unwrap();
    assert!(!bad.status.success());
}

#[test]
fn the_archive_is_the_same_every_time() {
    let build = fake_build();
    let sums: Vec<Vec<u8>> = (0..2)
        .map(|_| {
            let out = TempDir::new().unwrap();
            assert!(
                package(Path::new(ROOT), build.path(), out.path())
                    .status
                    .success()
            );
            fs::read(archive(out.path())).unwrap()
        })
        .collect();
    assert_eq!(sums[0], sums[1]);
}

#[test]
fn a_missing_binary_or_asset_fails_and_leaves_no_archive() {
    let out = TempDir::new().unwrap();
    // No release build at all.
    let empty = TempDir::new().unwrap();
    assert!(
        !package(Path::new(ROOT), empty.path(), out.path())
            .status
            .success()
    );

    // A project copy without the license.
    let copy = TempDir::new().unwrap();
    for name in ["Makefile", "Cargo.toml"] {
        fs::copy(Path::new(ROOT).join(name), copy.path().join(name)).unwrap();
    }
    Command::new("cp")
        .arg("-r")
        .arg(Path::new(ROOT).join("resources"))
        .arg(copy.path())
        .status()
        .unwrap();
    let build = fake_build();
    let done = package(copy.path(), build.path(), out.path());
    assert!(!done.status.success());
    assert!(
        fs::read_dir(out.path()).unwrap().next().is_none(),
        "{}",
        stderr(&done)
    );
}

/// Runs the packaging with a fake `tool` that exits 1 found first in PATH.
fn package_with_failing(tool: &str, out: &Path) -> Output {
    let bin = TempDir::new().unwrap();
    let fake = bin.path().join(tool);
    fs::write(&fake, "#!/bin/sh\nexit 1\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        bin.path().display(),
        std::env::var("PATH").unwrap()
    );
    let build = fake_build();
    Command::new("sh")
        .arg(script("package.sh"))
        .arg(out)
        .env("KSUI_ROOT", ROOT)
        .env("CARGO_TARGET_DIR", build.path())
        .env("SOURCE_DATE_EPOCH", "1700000000")
        .env("PATH", path)
        .output()
        .unwrap()
}

#[test]
fn a_failing_tar_or_gzip_fails_and_leaves_no_archive_or_checksum() {
    for tool in ["tar", "gzip"] {
        let out = TempDir::new().unwrap();
        let done = package_with_failing(tool, out.path());
        assert!(!done.status.success(), "{tool}");
        assert!(
            fs::read_dir(out.path()).unwrap().next().is_none(),
            "{tool}: {:?}",
            fs::read_dir(out.path()).unwrap().collect::<Vec<_>>()
        );
    }
}

#[test]
fn release_notes_are_only_the_section_of_that_version() {
    let dir = TempDir::new().unwrap();
    fs::write(
        dir.path().join("CHANGELOG.md"),
        "# Changelog\n\n## [Unreleased]\n\n- later\n\n## [0.2.0] - 2026-01-02\n\n### Added\n\n- new\n\n## [0.1.0] - 2026-01-01\n\n- old\n",
    )
    .unwrap();
    let notes = |version: &str| {
        Command::new("sh")
            .arg(script("release-notes.sh"))
            .arg(version)
            .env("KSUI_ROOT", dir.path())
            .output()
            .unwrap()
    };
    let found = notes("0.2.0");
    assert!(found.status.success());
    assert_eq!(
        String::from_utf8_lossy(&found.stdout).trim(),
        "### Added\n\n- new"
    );
    assert!(!notes("0.3.0").status.success());
}
