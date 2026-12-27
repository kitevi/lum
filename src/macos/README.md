# macOS Subcommand

`lum macos` sets the keyboard and the mouse the way lum has them, and installs Rosetta. macOS only; elsewhere it refuses to run. Why these are lum's own code is in ADR-0051.

## CLI Shape

```sh
lum macos keyboard [--dry-run]
lum macos mouse [--dry-run]
lum macos rosetta [--dry-run]
```

Each changes only what is not right yet, so a second run changes nothing. `--dry-run` says what that is.

- `keyboard`: a key held down repeats, fast and after a short delay.
- `mouse`: a tracking, a double-click and a scrolling speed, and neither pointer acceleration nor natural scrolling. macOS has one setting for natural scrolling, so the trackpad follows.
- `rosetta`: programs made for Intel Macs need Rosetta on Apple silicon. lum installs it with `softwareupdate` and accepts Apple's license for it. On an Intel Mac it does nothing.

The settings are in `KEYBOARD` and `MOUSE` in `mod.rs`, and lum writes them with `defaults write -g`. They work after logging out and back in. `defaults delete -g <setting>` puts macOS's own value back.

## Tests

`tests/macos_cli.rs` has scripts in place of `defaults`, `pkgutil` and `softwareupdate`, so it changes nothing on the machine.
