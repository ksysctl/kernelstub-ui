# Changelog

Notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org).

## [Unreleased]

### Added

- Drag options to change their order
- Suggestions when options work against each other, with a button to fix most of them
- The review step says when the order changes

### Fixed

- A restart is also asked for when only the order of the saved options changed

## [0.1.0] - 2026-12-18

First version.

### Added

- List of saved boot options, with plain-language explanations
- Status of each option: active, needs a restart, or active but not saved
- Adding and removing options, with a review step and warnings for risky changes
- Backup before every change, with restoring and deleting of backups
- Optional details: the exact command before a change, and what kernelstub printed
- Version number at the bottom of the window
- GPL-3.0-or-later license
