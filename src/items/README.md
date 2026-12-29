# Packages and Dotfiles Subcommands

`lum packages` is what lum installs itself, and `lum dotfiles` its setup for what comes from elsewhere. Both have the same commands, which take the name of anything in the group. Why it works this way is in ADR-0053.

## CLI Shape

```sh
lum packages list
lum packages status <name>
lum packages install <name>... [--force] [--dry-run]
lum packages update [<name>...] [--dry-run]
lum packages uninstall <name>... [--dry-run]

lum dotfiles list
lum dotfiles status <name>
lum dotfiles install <name>... [--dry-run]
lum dotfiles update <name>... [--dry-run]
lum dotfiles uninstall <name>... [--dry-run]
```

- `list` goes by the machine alone, without the network, so it does not know of a newer release.
- `status` shows one in detail: the latest release, or what an install would change.
- `install` installs what is missing and brings the rest up to date, so a second run changes nothing.
- `update` does the same for what lum has installed, and installs nothing new. `lum packages update` without a name goes through all of it. For `mise` and `homebrew` it also takes everything on the list to its newest version, which `install` leaves as it is.
- `uninstall` removes what `install` put there. `homebrew` and `rosetta` refuse.
- `--force` replaces an app or a tool that lum did not install, and installs a package again that is up to date.

One that fails does not stop the others: its error goes to stderr at once, the last line names all that failed, and lum exits 1. A name that lum does not know stops the command before anything changes.

## What There Is

| Category | Names | README |
| --- | --- | --- |
| `app` | `mgba`, `octomac`, `snes9x` | [`src/apps`](../apps/README.md) |
| `extension` | `ctagapult` | [`src/vscode`](../vscode/README.md) |
| `font` | `dmca-sans-serif` | [`src/fonts`](../fonts/README.md) |
| `tool` | `blood` | [`src/tools`](../tools/README.md) |
| `config` | `mpv`, `tern` | [`src/dotfiles`](../dotfiles/README.md) |
| `config` | `zsh` | [`src/zsh`](../zsh/README.md) |
| `list` | `homebrew` | [`src/homebrew`](../homebrew/README.md) |
| `list` | `mise` | [`src/mise`](../mise/README.md) |
| `macos` | `keyboard`, `mouse`, `rosetta` | [`src/macos`](../macos/README.md) |

`zsh` and the three of `macos` are partly lum's, and an install leaves the rest alone. All others are fully lum's: an install also replaces, deletes or uninstalls what lum did not put there.

What is not for this system is not there: `list` does not show it, and lum does not know its name.

## Adding One

Another app, tool, font or app configuration is an entry in its catalog. Something of a new kind implements `Item` and goes into `Group::items` in `mod.rs`.

- `state` does without the network, and never fails because something is not installed. What the states mean is in `State`.
- `install` is safe to repeat. It makes each change through `Run::step`, which says so and leaves it at that in a dry run.

## Tests

`tests/items_cli.rs` covers what the commands do with anything. Each category has a file of its own beside it.

A test that runs `list` or a bare `update` needs a `PATH` of its own, or lum asks the real `code`, `mise` and `brew`. `Home` in `tests/common/mod.rs` has that, a home folder and no network.
