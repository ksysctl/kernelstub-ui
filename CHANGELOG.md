# Changelog

Notable changes to this project. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning](https://semver.org).

## [Unreleased]

### Security

- Update `zbus` to 5.19.3 and 6.12.0, and `zvariant` to 5.15.3, which fix D-Bus messages that could
  cut the app off from D-Bus, use up its memory or make it crash, and a deadlock
  (RUSTSEC-2026-0724, RUSTSEC-2026-0740, RUSTSEC-2026-0741, RUSTSEC-2026-0752)

## [0.2.0] - 2026-12-19

### Added

- Translations: the texts are in `i18n/` and the app uses the language of the desktop, with
  English for anything missing; see "Translating" in the README
- Drag options to change their order, or move them with the Move up and Move down buttons of
  each row, which work with the keyboard and keep the focus on the moved option
  (disabled while a dialog is open). A dialog starts with the focus on Cancel
- Release packaging: `scripts/check-version.sh`, `scripts/package.sh` and a `Package` workflow that
  builds a `.tar.gz` and a SHA-256 checksum
- Merging a new version into `master` creates its tag and a GitHub release with those files and
  the notes from this changelog
- Desktop launcher, icon and AppStream metadata, and `make install` / `make uninstall`
- Suggestions when options work against each other, with a button to fix most of them
- The review step says when the order changes
- A "Loading…" status: options and backups are read in the background at startup, on reload,
  discard and after a change, and what you typed and the saved notice are kept
- Backups that cannot be read are skipped and counted, and a backups folder that cannot be
  listed is reported apart from the options; "Delete older" checks the older backups first and
  confirms the exact readable ones
- Spacing follows the COSMIC theme and density, and the details use the theme's monospace text size, with a line height that grows with it

### Fixed

- Only the newest five backups are read when listing, so many backups no longer slow the start
- While applying or deleting backups the window does one thing at a time: controls that change
  something look disabled and do nothing, the footer says what is running, and a late or
  repeated result can no longer overwrite newer backups or messages
- The review step scrolls its changes, warnings, result and plan inside the window, so Apply and
  Cancel stay visible at any text size, and so do the buttons of the delete confirmation. Long
  options and backup names wrap instead of running under the buttons
- Restoring a backup, and applying, now refuse new managed, malformed or repeated options and
  name the one at fault. Managed options that are already saved cannot be removed or dragged
- Backups are made private to your user (folder `0700`, files `0600`); existing folders are not changed
- Deleting backups only accepts plain backup names and deletes nothing if one is wrong
- If some backups cannot be deleted, the others still are, and a message names the ones that failed
- Links and folders in the backups folder are ignored
- Options that appear more than once: removing or undoing one copy no longer affects the others
  or reports a new order, and keeping the last value of a conflict leaves other options alone
- After a failed change the app reads the saved options again and says whether they are
  unchanged, as requested or different, offers a Reload button and keeps the log
- A command that exits with an error is always shown as a failure, and exit codes 126 and
  127 no longer claim that authorization was refused or that nothing changed
- The real command is run with the full path `/usr/bin/pkexec`
- Restoring a backup no longer replaces your pending changes: cancelling the review (or pressing
  Escape) keeps them, a backup equal to the saved options changes nothing, and after a failed
  restore its options stay as pending changes to try again
- While a review or delete confirmation is open, the controls behind it are ignored, so what is
  applied is what was reviewed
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
