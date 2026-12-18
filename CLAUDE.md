# kernelstub-ui

- Keep `README.md` up to date: any change to features, requirements, commands or
  how changes are applied must update it in the same commit.
- Never use `kernelstub --dry-run` as a preview: 3.1.4 still saves the configuration.
- Never use `kernelstub --delete-options` for partial removal: it shuffles the rest.
- Tests must not run the real kernelstub or write to `/etc` or `/boot`.
