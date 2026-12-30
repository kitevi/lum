# VS Code, Configuration and Setup Subcommands

`lum vscode` gives VS Code the extensions lum bundles. `lum configuration` keeps the configuration of mpv and Tern exactly as lum has it; both are all lum's. `lum setup` is what lum only partly owns: zsh, K1 and macOS settings. All three have the same commands, over one catalog with one state and plan for every item. `lum mise` and `lum homebrew` own their package managers and lists themselves. `lum packages` and the desktop app catalog are gone; on macOS mGBA and Snes9x are Homebrew casks. Why it works this way is in [`CONTEXT.md`](../../CONTEXT.md).

## CLI Shape

```sh
lum vscode list
lum vscode status <name>...
lum vscode install [<name>...] [--force] [--dry-run]
lum vscode update [<name>...] [--dry-run]
lum vscode uninstall <name>... [--dry-run]

lum configuration list
lum configuration status <name>...
lum configuration install [<name>...] [--dry-run]
lum configuration update [<name>...] [--dry-run]
lum configuration uninstall <name>... [--dry-run]

lum setup list
lum setup status <name>...
lum setup install <name>... [--dry-run] [--yes]
lum setup update [<name>...] [--dry-run] [--yes]
lum setup uninstall <name>... [--dry-run] [--yes]

lum mise list
lum mise config
lum mise status
lum mise install [--dry-run]
lum mise update [--dry-run]
lum mise uninstall [--dry-run]

lum homebrew list
lum homebrew config
lum homebrew status
lum homebrew install [--dry-run]
lum homebrew update [--dry-run]
lum homebrew uninstall [--dry-run]

lum font
```

- `list` goes by the machine alone, without the network, so it does not know of a newer release. One exception: when `blood` is installed in VS Code, its `list` checks upstream at most once every 6 hours (with a 15-minute backoff after a failed check) so a new grammar can show as `outdated`.
- `status` shows one or more in detail: the latest release, or what an install would change.
- `install` installs what is missing and brings the rest up to date, so a second run changes nothing. For `vscode` and `configuration`, no name installs every item; `setup` always names what it may delete.
- `update` brings what lum has installed or set up up to date, and skips what is not lum's or is unavailable. Without a name it goes through every item in the group. `lum mise update` and `lum homebrew update` upgrade their list items only when something is outdated.
- `uninstall` removes what `install` put there. `rosetta` refuses.
- `--force` installs a VS Code extension again that is up to date.
- `setup` shows each item's plan and asks `Apply <name>? [y/N]` before changing it, or `Uninstall <name>? [y/N]` before removing it. No is the default; `--yes` skips the questions. Without a terminal it fails before changing anything unless `--yes` is passed; `--dry-run` never asks.

A name from another group says which command to use, for example ``ctagapult is a vscode item; use `lum vscode install ctagapult``` or ``mpv is a configuration item; use `lum configuration install mpv```. `mise` and `homebrew` have their own commands, so `lum setup install mise` says to use `lum mise install`, and `lum setup install homebrew` says to use `lum homebrew install`. One that lum does not know at all stops the command before anything changes.

One that fails does not stop the others: its error goes to stderr at once, the last line names all that failed, and lum exits 1. Ctrl-C at a setup question, or a missing terminal when one is needed, stops the whole command.

## How State and Plans Work

Every item has two methods:

- `state` is local and offline. It says `installed`, `outdated` (an install would change something locally), `unmanaged`, `not installed` or `unavailable`. `Installed` means an install plan is empty locally. A configuration whose app is not on `PATH`, or an item whose platform is not supported, is `unavailable`; `install` and `update` fail before changing anything.
- `plan` says what an install or update would do, without changing anything. It may ask the network or an external manager. `status` and `--dry-run` print the plan; `install` and `update` execute it. An item can add extra `status` lines after the state.

That keeps `list` honest: a drifted VS Code extension version, missing scripts, extra mise tools and extra Homebrew packages all count as `outdated`. Except for `blood`'s 6-hour cached grammar target (see above), a newer upstream release is not local state; only `status` and `update` look it up.

An item also says whether lum owns all of it (`full`) or only a marked part (`partial`), and whether it can be uninstalled.

## What There Is

| Category | Names | Group | README |
| --- | --- | --- | --- |
| `extension` | `blood`, `ctagapult` | vscode | [`src/vscode`](../vscode/README.md) |
| `config` | `mpv`, `tern` | configuration | [`src/dotfiles`](../dotfiles/README.md) |
| `config` | `zsh` | setup | [`src/zsh`](../zsh/README.md) |
| `linux` | `disable-k1` | setup | [`src/k1`](../k1/README.md) |
| `macos` | `keyboard`, `mouse`, `rosetta` | setup | [`src/macos`](../macos/README.md) |

`mise` and `homebrew` are not items in any group: they have their own [`lum mise`](../mise/README.md) and [`lum homebrew`](../homebrew/README.md) commands, which own the manager itself and its global config or Brewfile. Blood's compiler is on mise's list; its VS Code extension is `blood` under `lum vscode`. Tern's font is not an item either: Fontist installs it through mise, and `lum font` is the direct alias for that install.

`zsh`, `disable-k1`, `keyboard`, `mouse` and `rosetta` are partly lum's, and an install leaves the rest alone. All others, including `mpv` and `tern`, are fully lum's: an install also replaces, deletes or uninstalls what lum did not put there. Tern's plugins are installed and removed through Tern's own command line.

Platform support is checked when something runs, not when it is listed: every item is shown on every system, and one not supported here is `unavailable`. Named commands fail with the platform reason before changing anything, and a bare `update` skips it.

## Adding One

Another configuration or setup item is an entry in its catalog. A bundled VS Code extension is another `Extension` in `src/vscode/mod.rs` (Blood's grammar is `blood` in `src/vscode/blood.rs`). Something of a new kind implements `Item` and goes into `Group::items` in `mod.rs`. An app configuration belongs to `Group::Configuration` in `src/dotfiles/catalog.rs`.

- `state` does without the network, and never fails because something is not installed.
- `plan` returns the changes an install or update would make. Each step goes through `Plan`, which prints it and leaves it at that in a dry run.
- `uninstall` removes it, and `uninstall_refusal` says why when it cannot.
- `ownership` says whether lum owns all of it or only a marked part.

## Tests

`tests/items_cli.rs` covers what the commands do with anything. Each category has a file of its own beside it; `tests/vscode_cli.rs` covers the bundled extensions, `tests/configuration_cli.rs` covers mpv, Tern, Tern's plugins and the Fontist font, `tests/zsh_cli.rs` covers zsh, `tests/k1_cli.rs` covers K1 and `tests/macos_cli.rs` covers macOS settings.

A test that runs `list` or a bare `update` needs a `PATH` of its own, or lum asks the real `code`, `mise` and `brew`. `Home` in `tests/common/mod.rs` has that, a home folder and no network.
