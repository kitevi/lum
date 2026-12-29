# macOS

`lum dotfiles install keyboard mouse` sets both the way lum has them, and `rosetta` installs Rosetta. macOS only; elsewhere lum does not know the names. Why these are lum's own code is in ADR-0053.

- `keyboard`: a key held down repeats, fast and after a short delay.
- `mouse`: a tracking, a double-click and a scrolling speed, and neither pointer acceleration nor natural scrolling. macOS has one setting for natural scrolling, so the trackpad follows.
- `rosetta`: programs made for Intel Macs need Rosetta on Apple silicon. lum installs it with `softwareupdate` and accepts Apple's license for it. An Intel Mac does not have it.

The commands are those of [`lum dotfiles`](../items/README.md).

- `install` changes only what is not right yet, so a second run changes nothing.
- `uninstall` deletes the settings that have lum's value, so that macOS's own apply again. macOS has no way to uninstall Rosetta.
- The keyboard and the mouse count as installed once all of their settings have lum's value. A few of them alone can be your own.

The settings are in `KEYBOARD` and `MOUSE` in `mod.rs`, and lum writes them with `defaults write -g`. They work after logging out and back in.

## Tests

`tests/macos_cli.rs` has scripts in place of `defaults`, `pkgutil` and `softwareupdate`, so it changes nothing on the machine.
