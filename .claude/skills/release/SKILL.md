---
name: release
description: Prepare a release pull request for kernelstub-ui with the version bump, changelog and checks done, ready to approve and merge. Use when the user asks to release, cut a version, bump the version, or save what is in master as a new version.
argument-hint: "[version]"
---

# Prepare a release PR

Invoking this skill authorizes one release branch, one commit, its push and one PR.
Merging the PR publishes the release: `.github/workflows/release.yml` creates the tag and the GitHub
release. So never merge it yourself unless the user asks, and never create the tag by hand.

Requested version (may be empty): $ARGUMENTS

## 1. Check the starting point

- Run `git status --short`, `git fetch --tags origin`, `git tag`, and
  `gh pr list --state open --json number,title,headRefName`.
- If the working tree has changes, stop and ask. Do not stash or include them.
- If a release PR is already open, stop and give its link.
- Branch from the remote, not from a local branch: read `Cargo.toml` and `CHANGELOG.md` with
  `git show origin/master:<file>`.
- If `Unreleased` is empty, stop: there is nothing to release.
- Compare `Unreleased` with `git log --no-merges` since the last version. If a user-visible change is
  missing from it, add it and say so in the PR.

## 2. Choose the version

Use the requested version if there is one; it must be higher than the current one and have no tag.
Otherwise choose from `Unreleased`, and say why in the PR:

- Only fixes: patch (0.2.0 → 0.2.1)
- New features, or breaking changes while the version is 0.x: minor (0.2.0 → 0.3.0)
- Breaking changes from 1.0.0 on: major. Ask before going from 0.x to 1.0.0.

## 3. Update the files

Run `git switch -c release/<VERSION> --no-track origin/master`, then change only:

- `Cargo.toml`: the `[package]` version
- `Cargo.lock`: the version of the `kernelstub-ui` package, and no dependency
- `README.md`: the `Latest version: **<VERSION>**` line
- `CHANGELOG.md`: keep an empty `## [Unreleased]` and put its content under `## [<VERSION>] - <YYYY-MM-DD>`
- `resources/io.github.ksysctl.KernelstubUi.metainfo.xml`: a new `<release version="<VERSION>" date="<YYYY-MM-DD>"/>` first in the list

Read `git diff` and confirm that nothing else changed.

## 4. Check

All of these must pass. Show real failures and stop; do not open the PR with a failing check.

```sh
scripts/check-version.sh v<VERSION>
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets
```

## 5. Commit, push and open the PR

- Commit as `Release <VERSION>`, push the branch, and open a PR to `master` with the same title.
- The PR body has: a short summary of the release, why this version number, the checks that ran,
  and that merging it creates the tag `v<VERSION>` and the GitHub release.

## 6. Wait for CI and report

Run `gh workflow run package.yml --ref release/<VERSION>` to prove that the package builds before
the merge, and watch it and `gh pr checks <number> --watch` in the background. Fix failures caused by the release changes;
report any other failure instead of working around it.

Finish with the PR link, the version and why, and the CI and package results.
Say it is ready to merge only if both passed, and that merging publishes the release.
