# Boot Options (kernelstub-ui)

A friendly COSMIC app to view and change kernel boot options on Pop!_OS.
It is a front end for [kernelstub](https://github.com/pop-os/kernelstub), the
command-line tool Pop!_OS uses to manage them.

Latest version: **0.2.0** ([changelog](CHANGELOG.md))

> **Early version.** Wrong boot options can stop a computer from starting.
> Read [If the computer does not start](#if-the-computer-does-not-start) first.

## Features

- Lists your saved boot options and explains common ones in plain language
- Shows which are active, which need a restart, and which are active but not saved
- Adds, removes and reorders options (drag the handle, or use the Move up and Move down buttons
  of each row, which also work with the keyboard), with a review step and warnings for
  risky changes. An option repeated in the list is handled one copy at a time
- Points out options that work against each other, such as `quiet` with
  `systemd.show_status=true`, and suggests a fix you can review first
- Can show details: the exact command before a change, and what kernelstub printed after it,
  in a small box that scrolls and can be expanded
- Backs up the configuration before every change, and can restore or delete backups
  (links and folders among the backups are ignored, and only plain backup names can be deleted).
  Cancelling a restore keeps your pending changes; if a restore fails, its options become
  pending changes to try again
- Reads the configuration and backups in the background. Only the newest five backups are read,
  and unreadable ones are skipped and counted. "Delete older" checks the older ones first, then
  asks before deleting the readable ones
- Checks restored options like added ones: new managed, quoted, malformed or repeated options are
  refused. Options that are already saved are accepted as they are
- Asks for an administrator password only when you apply a change
- Does one thing at a time: while applying or deleting backups, everything that changes something
  is disabled and the footer says what is running. Scrolling and details stay usable

`root`, `initrd` and `ro` are managed by the system, so the app shows them but
does not let you change them.

## Requirements

- Pop!_OS on a UEFI computer, booting with systemd-boot and kernelstub
- [Rust](https://rustup.rs) 1.93 or newer
- Build packages: `sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev`

## Run

```sh
cargo run --release
```

To print the current options in a terminal instead, without changing anything:

```sh
cargo run --example show
```

## Install

```sh
make
sudo make install
```

`make` builds as your user; `make install` only copies files, so it never builds as root. It
installs the program, launcher, icon, metadata and license under `/usr/local`. Use
`PREFIX=/usr` (or any other) to change that, and `DESTDIR=…` to stage the files for packaging.
The launcher starts the app as your user, without asking for a password.

To remove it, run `sudo make uninstall` (with the same `PREFIX`). It deletes only those files.

## How changes are applied

1. The app checks that the saved options have not changed since they were loaded.
2. It copies `/etc/kernelstub/configuration` to `~/.local/state/kernelstub-ui/backups/`
   (or under `$XDG_STATE_HOME`, if set). If that fails, it stops. New backup
   folders and files are private to your user (`0700` and `0600`); a folder that
   already exists keeps its permissions.
3. It runs `kernelstub --options=… -vv` through `/usr/bin/pkexec` with the complete list.
   To remove every option it uses `--delete-options=…` instead.
4. It reads the configuration again, even if the command failed, to confirm that the
   options were saved. A command that exits with an error is reported as a failure, and the
   message says whether the saved options are unchanged, as requested, different from both
   or could not be checked. In the last three cases the app offers a Reload button and
   keeps the log. The boot entries themselves are not checked.

The preview is worked out by the app. It does not use `kernelstub --dry-run`,
because kernelstub 3.1.4 saves the new options even in a dry run.

## If the computer does not start

kernelstub gives the previous kernel's boot entry the same options, so choosing
the older kernel does not undo a bad option. Instead:

1. Hold <kbd>Space</kbd> while starting up to open the boot menu.
2. Select Pop!_OS and press <kbd>e</kbd> to edit its options for this start only.
3. Remove the bad option and press <kbd>Enter</kbd>.
4. Once started, remove the option in the app or restore a backup.

If the menu does not open, start from a Pop!_OS live USB to repair the system.

## Releasing

Merging a pull request that sets a new version into `master` publishes it: the `Release` workflow
builds the package, then creates the tag `v<VERSION>` and the GitHub release.

1. Set the new version in `Cargo.toml` and `Cargo.lock` (`cargo build` updates it), in the
   "Latest version" line above, in `CHANGELOG.md` (move `Unreleased` under the new version) and in the
   release list of the metainfo file.
2. Run `scripts/check-version.sh` (or `scripts/check-version.sh v<VERSION>`): it fails and names
   every file that does not match. `tests/version.rs` and `tests/release.rs` check the same.
3. To try packaging without a tag, run the `Package` workflow by hand (a dry run). Pushing a tag
   `v<VERSION>` runs it too and requires the tag to be exactly `v<VERSION>`.

The `Package` workflow builds with `cargo build --release --locked` and runs `scripts/package.sh dist`
(also usable locally after `cargo build --release --locked`). It uploads, as workflow artifacts,
`kernelstub-ui-<version>-<arch>-linux.tar.gz` and its `.sha256`. The archive holds one folder with
`usr/bin/kernelstub-ui`, the launcher, icon, AppStream metadata and the license under `usr/share/`
(the files `make install PREFIX=/usr` copies). It is reproducible for the same commit.

To verify a download, put both files in one folder, run `sha256sum -c kernelstub-ui-*.sha256`,
then `tar -xzf kernelstub-ui-*.tar.gz` and copy the files you want. Do not run it as root before
you have read what it contains.

The `Release` workflow attaches those two files to the release, with the notes of that version from
`CHANGELOG.md`. It does nothing when the version already has a tag, and only its last job can write
to the repository. If it fails before publishing, run it again. If a published release is wrong, keep
its tag (without it, the next push to `master` would publish that version again), fix the problem
and release a new patch version.

## Development

```sh
cargo fmt --check
cargo build --locked
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
```

These are the same checks as the CI workflow (`.github/workflows/ci.yml`, on Ubuntu 24.04 with
the build packages above), which also builds with Rust 1.93 to check the minimum version.
A weekly audit of `Cargo.lock` against [RustSec](https://rustsec.org) advisories runs in
`audit.yml`; locally, run `cargo install cargo-audit --locked` and then `cargo audit`.
Dependabot opens weekly pull requests for Cargo dependencies (minor and patch updates grouped)
and GitHub Actions. They are never merged automatically: review and merge them yourself.

Tests are in `tests/`, with one file per module. They use a stand-in for kernelstub and
never touch the real configuration.
Coding agents should follow [AGENTS.md](AGENTS.md).

The layout is not covered by tests. After changing a view, check it by hand with 30 changes, long
option values (no spaces), warnings, a long backup name and a long text in the add field, at
720x640 and 600x480, at normal and increased text scale, using a fake backend and never applying:

- The review dialog (and the delete confirmation) scrolls its list in the space left in the window; Apply and
  Cancel and the boot-risk notice stay visible, also with a long translated notice
- Focus starts on Cancel when a dialog opens, Tab and Shift+Tab stay between its buttons, and Cancel (or
  Escape) closes the dialog after scrolling to the last change
- Long options and backup names wrap and nothing runs under a button
- The footer buttons and the add field stay usable
- Spacing comes from the theme (`cosmic::theme::spacing()`), and the details use the theme's monospace text, with a line height relative to the text size:
  compare dark, light and high contrast, and the compact, standard and spacious density
  (COSMIC Settings, Desktop, Appearance), and check that the long command output, the warnings,
  the focus rings and the disabled buttons are readable and that the drag handle stays at least 32 pixels wide

Keyboard sequence for reordering, also with a fake backend and never applying: Tab to the add field,
type an option, Tab to Add and press Enter. Tab to the Move up button of the last row and press
Enter: the row moves up and the focus ring stays on its Move up button; keep pressing Enter until
the row is first, when the focus moves to its Move down button. Tab to Review changes and press
Enter, check the new order is listed, then Tab to Cancel and press Enter (or press Escape).
The first row's Move up and the last row's Move down are disabled, but Tab still stops on them.
While a dialog is open the move buttons are disabled and keyboard moves are refused.
A screen reader should say, for example, "Move quiet up, position 2 of 5"; this has not been tested.

| Folder | Purpose |
|---|---|
| `src/app/` | The window: its state, messages and drawing code (`view/`) |
| `src/apply/` | Backups and running kernelstub |
| `src/boot/` | Reads saved and active options |
| `src/describe/` | Plain-language descriptions |
| `src/edit/` | Checks, previews, warnings and suggestions |
| `src/localize/` | Loads the translations and picks the language of the desktop |
| `i18n/` | Texts of the app, one folder per language (`en` is the original), built into the program |
| `images/` | Images built into the app |
| `scripts/` | Version check, packaging and release notes, used by the `Package` and `Release` workflows |
| `resources/` | Launcher, icon and AppStream metadata, installed by the `Makefile` |

`src/main.rs` only opens the window.

## Translating

The texts are in `i18n/en/kernelstub_ui.ftl` ([Fluent](https://projectfluent.org) format). To add a
language, copy `i18n/en` to `i18n/<language>` (for example `i18n/es`), translate the values and keep
the ids and `{ $placeholders }`, then build and try it with `LANG=es cargo run`. The catalogs are
built into the program, so nothing else needs installing. English is used for a language that has no
catalog and for any message that is missing from one. Kernel options, paths, commands and what
kernelstub prints are not translated. The launcher and AppStream metadata stay in English; add
translated names there with `Name[es]=` in the `.desktop` file and `xml:lang` in the metainfo.

## License

Copyright (C) 2026 Moises Brenes

Free software under the [GNU General Public License](LICENSE), version 3 or later.
It comes with no warranty.
