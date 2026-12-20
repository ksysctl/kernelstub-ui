# Texts of Kernelstub UI. To translate, copy this folder to i18n/<language>/ and translate the
# values only: keep the ids and the { $placeholders } as they are.
# Not translated: kernel options such as quiet or loglevel=4, paths, commands and what kernelstub prints.

window-title = Boot Options
version = Version { $version }
loading = Loading…

## Buttons

button-reload = Reload
button-discard = Discard
button-review = Review changes
button-apply = Apply
button-cancel = Cancel
button-add = Add
button-remove = Remove
button-undo = Undo
button-restore = Restore
button-delete = Delete
button-delete-older = Delete older
button-expand = Expand
button-collapse = Collapse
show-details = Show details

## Window

status-applying = Applying changes…
status-deleting = Deleting backups…
status-checking = Checking backups…
status-pending = Changes not applied yet
restart-needed = Some saved changes are not in use yet. Restart to apply them.
backups-problem = Backups: { $problem }
notice-saved = Saved. Restart to use the new options.
notice-backup-matches = That backup matches the saved options.
notice-none-readable = None of the older backups can be read, so none can be deleted.

## Sections and rows

section-options = Your options
section-unsaved = Active but not saved
section-system = Managed by the system
section-suggestions = Suggestions
section-backups = Backups
row-removed = Will be removed
row-added = Will be added
row-managed = Managed by the system
row-moving = Moving
row-active = Active
row-after-restart = After restart
row-session = This session only
add-placeholder = Add an option, such as nomodeset
no-description = No description available
move-up = Move up
move-down = Move down
move-up-name = Move { $option } up, position { $position } of { $count }
move-down-name = Move { $option } down, position { $position } of { $count }
suggestion-result = Result: { $options }

## Backups

backups-older =
    { $count ->
        [one] Older backups: { $count }
       *[other] Older backups: { $count }
    }
backups-skipped =
    { $count ->
        [one] Not listed because they are unreadable or malformed: { $count }
       *[other] Not listed because they are unreadable or malformed: { $count }
    }
backups-skipped-names = { $note } ({ $names })
delete-title =
    { $count ->
        [one] Delete this backup?
       *[other] Delete { $count } backups?
    }
delete-body = This cannot be undone. Your current boot options do not change.

## Review

review-title = Apply these changes?
review-body = A wrong option can stop the computer from starting. The current options are backed up first.
review-add = Add: { $option }
review-remove = Remove: { $option }
review-reorder = Change the order
review-warning = Warning: { $warning }
review-result = Result: { $options }
review-result-none = Result: no options

## Plan of the steps taken when applying

plan-backup = Back up { $config } to { $backups }
plan-run = Run: { $command }
plan-copy = kernelstub copies the current and previous kernels to the EFI partition
plan-rewrite = kernelstub rewrites their boot entries with the new options
plan-save = kernelstub saves the options in { $config }

## Results of applying

error-no-home = Could not find your home folder for backups.
error-changed = The saved options changed in the meantime. Reload and try again.
error-with-state = { $error }. { $state }
apply-not-saved = kernelstub did not save the options as requested.
apply-refused = Authorization may have been refused, or the command could not run.
apply-failed-reason = kernelstub failed: { $reason }.
apply-failed-code = kernelstub failed with exit status { $code }.
apply-stopped = kernelstub was stopped before it finished.
apply-outcome = { $reason } { $state }
saved-unchanged = The saved options did not change.
saved-requested = The new options were saved, but kernelstub reported a problem, so the boot entries may not match.
saved-different = The saved options are now different from both the old and the requested ones.
saved-unknown = The saved options could not be checked.

## Errors. { $error } comes from the system and is not translated.

error-read = Could not read { $path }: { $error }
error-read-all = Could not read all of { $path }: { $error }
error-parse = The kernelstub configuration is not valid: { $error }
error-run = Could not run { $command }: { $error }
backup-bad-name = { $name } is not a backup name, so nothing was deleted.
backup-delete-failed = Could not delete: { $list }
backup-save-failed = Could not make a backup, so nothing was changed: { $error }

## Checks of an option

check-duplicate = { $option } is already in the list.
check-managed = { $option } is managed by the system and cannot be set here.
check-quotes = { $option } has quotes, which are not supported.
check-invalid = { $option } is not a valid kernel option.

## Warnings

warn-repeated = { $key } is set more than once; usually the last one wins.
warn-wrong-value = A wrong { $key } value can stop the system from starting.
warn-mitigations-off = mitigations=off makes the computer less secure.
warn-nvidia-removed = Without nvidia-drm.modeset the desktop may not start on NVIDIA.

## Conflicts

conflict-repeated = { $key } is set more than once. Only the last one, { $kept }, is used.
conflict-keep = Keep only { $kept }
conflict-show-status = { $status } keeps service messages on screen, even with quiet.
conflict-remove = Remove { $option }
conflict-loglevel = { $option } has no effect, because quiet comes after it and replaces it.
conflict-move = Move { $option } after quiet
conflict-debug = debug shows more startup messages, while quiet hides them.
conflict-nomodeset = nomodeset asks for basic graphics only, which works against { $nvidia }.

## Descriptions of kernel options

describe-quiet = Hides most kernel messages while starting up
describe-splash = Shows a graphical splash screen while starting up
describe-ro = Mounts the system disk read-only at first, so it can be checked safely
describe-rw = Mounts the system disk writable from the start
describe-nomodeset = Uses basic graphics only; helps when the screen stays black
describe-root = The disk that holds your system. Startup fails if this is wrong
describe-initrd = The startup image loaded together with the kernel
describe-resume = Where the system restores from after hibernation
describe-loglevel = How many kernel messages appear on screen, from 0 (fewest) to 7 (most)
describe-show-status = Whether service status messages appear while starting up
describe-nvidia-modeset-on = Lets the NVIDIA driver manage the display, which Wayland needs
describe-nvidia-modeset = Whether the NVIDIA driver manages the display
describe-mem-sleep = Which sleep mode is used when the computer suspends
describe-iommu = Device isolation, used to pass hardware to virtual machines
describe-mitigations-off = Turns off processor security protections for more speed
describe-mitigations = Controls processor security protections
