//! Keeps every mention of the version in line with `Cargo.toml`.

use kernelstub_ui::VERSION;

#[test]
fn readme_shows_the_current_version() {
    let readme = include_str!("../README.md");
    assert!(readme.contains(&format!("Latest version: **{VERSION}**")));
}

#[test]
fn changelog_starts_with_the_current_version() {
    let latest = include_str!("../CHANGELOG.md")
        .lines()
        .filter_map(|line| line.strip_prefix("## [")?.split(']').next())
        .find(|name| *name != "Unreleased");
    assert_eq!(latest, Some(VERSION));
}
