# macOS

`lum setup install keyboard mouse` sets both the way lum has them, and `rosetta` installs Rosetta. They are listed on every system; outside macOS they are `unavailable` and commands fail with the platform reason. Why these are lum's own code is in [`CONTEXT.md`](../../CONTEXT.md).

- `keyboard`: a key held down repeats, fast and after a short delay.
- `mouse`: a tracking, a double-click and a scrolling speed, and neither pointer acceleration nor natural scrolling. macOS has one setting for natural scrolling, so the trackpad follows.
- `rosetta`: programs made for Intel Macs need Rosetta on Apple silicon. lum installs it with `softwareupdate` and accepts Apple's license for it. On an Intel Mac it is listed as `unavailable`.

The commands are those of [`lum setup`](../items/README.md).

- `install` changes only what is not right yet, so a second run changes nothing.
- `uninstall` deletes the settings that have lum's value, so that macOS's own apply again. macOS has no way to uninstall Rosetta.
- The keyboard and the mouse are `outdated` while only some of their settings have lum's value, so `update` finishes them. `install` changes only what is not right yet.

The settings are in `KEYBOARD` and `MOUSE` in `mod.rs`, and lum writes them with `defaults write -g`. They work after logging out and back in.

## Tests

`tests/macos_cli.rs` has scripts in place of `defaults`, `pkgutil` and `softwareupdate`, so it changes nothing on the machine.
