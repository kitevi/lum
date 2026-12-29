# Homebrew

`lum homebrew` owns [Homebrew](https://brew.sh) and what is on lum's list, `config/Brewfile`: the macOS `mpv` formula and the casks. It installs Homebrew itself where it is missing, installs what is on the list, and uninstalls everything else without asking. A second install says it is up to date and runs nothing. Machine-changing commands run on macOS and Linux; `list` and `config` show on every platform. Why it works this way is in [`CONTEXT.md`](../../CONTEXT.md).

Homebrew casks exist only on macOS, and `mpv` is on the Brewfile only on macOS: on Linux the package manager provides it, since conda-forge's build has no Lua or windowing output. The Brewfile marks both with `if OS.mac?`, so Homebrew skips them on Linux. `lum homebrew list` shows every entry on every platform and `lum homebrew config` prints the whole file; only machine-changing commands are gated by platform.

## Commands

```sh
lum homebrew list
lum homebrew config
lum homebrew status
lum homebrew install [--dry-run]
lum homebrew update [--dry-run]
lum homebrew uninstall [--dry-run]
```

- `list` prints every formula, cask and tap on lum's list on every platform, with their kind. It reads nothing outside lum.
- `config` prints `config/Brewfile` as it is, without changing anything.
- `status` shows the state and what an install would change.
- `install` does this in order and stops at the first step that fails:
  1. Homebrew's own installer, where there is no `brew`. It says what it is about to do and asks for your password.
  2. Writes `config/Brewfile` into lum's Homebrew config folder, `$XDG_CONFIG_HOME/homebrew/Brewfile` or `~/.config/homebrew/Brewfile`, and deletes anything else in it.
  3. `brew analytics off`, before the first change.
  4. `brew bundle install --no-upgrade`, when something is missing. What is there already stays at its version.
  5. `brew bundle cleanup --force` for formulae, casks and taps, when something is not on the list.
- `update` checks with `brew bundle check --verbose` and runs `brew bundle install --upgrade` only when something is missing or outdated.
- `status` and `--dry-run` print what Homebrew would install and uninstall, and change nothing.
- `list` is offline. It says `outdated` when lum's Brewfile is missing or differs, something on it is missing, or something not on it would be removed.
- `uninstall` deletes lum's Brewfile and runs `brew bundle cleanup --force` with an empty list, uninstalling the packages and casks that were on it. Homebrew itself and its taps stay. It refuses when the Brewfile is not lum's.

## What Is Uninstalled

Every formula, cask and tap that is not on the list and that nothing on it needs. The Brewfile holds macOS `mpv` and casks, with their taps, so on Linux this leaves Homebrew with no formulae of lum's; every other command-line tool is on [mise's list](../mise/README.md). An app keeps its settings and data, since lum does not have Homebrew `--zap` them. What did not come from Homebrew, such as an app from the App Store, stays.

Homebrew may quit an app to uninstall it, but never the terminal that lum runs in.

## Changing the List

Change `config/Brewfile`, run `cargo local-install`, then `lum homebrew install`. The list is public.

- Command-line tools go on [mise's list](../mise/README.md) instead, except `mpv`: conda-forge's build has no Lua or windowing output, so Linux takes it from the package manager and macOS from Homebrew. This Brewfile holds macOS `mpv`, casks and taps.
- Tern, the terminal, is the cask `stencil-tern`; the formula named `tern` is something else. `lum configuration` keeps its configuration.
- mGBA (`mgba-app`) and Snes9x (`snes9x`) are casks for macOS. lum no longer installs them itself.
- Homebrew loads nothing from a tap other than its own unless it is told to trust it. `trusted: true` does that for the one app.

## Tests

`tests/homebrew_cli.rs` runs on Linux and macOS in a temporary home folder with a script in place of `brew` that marks missing, outdated and extra packages, so it shows which commands lum runs and not what Homebrew makes of the list. `--dry-run` shows that on your own machine.
