# mise

`lum dotfiles install mise` makes [mise](https://mise.jdx.dev) match lum's list of runtimes and command-line tools, `config/config.toml`. It installs what is missing and uninstalls everything else without asking. A second run changes nothing. It runs on Linux, macOS and Windows. Why it works this way is in ADR-0053.

mise itself comes from `lum dotfiles install homebrew` on a Mac and from the package manager elsewhere. Without it lum changes nothing and fails.

## What the Commands Do

The commands are those of [`lum dotfiles`](../items/README.md). `install` does this in order and stops at the first step that fails:

1. mise's config folder gets the list, and everything else in it is deleted. The code is that of [mpv's and Tern's](../dotfiles/README.md). The folder is `$MISE_CONFIG_DIR`, else `mise` in `$XDG_CONFIG_HOME` or `~/.config`, on Windows too.
2. `mise install` installs what is missing. What is there already stays at its version.
3. `mise prune` uninstalls what is not on the list.

- `update` runs `mise upgrade` before step 3, which takes every tool to its newest version. So does `upd` in [lum's zsh block](../zsh/README.md).
- `status` and `--dry-run` print what each step would do, and change nothing.
- `list` has mise say whether something on the list is missing. It does not tell what else is there.
- `uninstall` deletes the list and has mise uninstall what was on it. It refuses when the list is not lum's.

## What Is Uninstalled

Every tool and version that is not on the list, those that `mise use -g` added included. Two kinds stay: a version that a project asks for in its own `mise.toml`, if mise has been used there, and one that is running.

## Changing the List

Change `config/config.toml`, run `cargo local-install`, then `lum dotfiles install mise`. The list is public. `os` keeps a tool to the systems that have it.

Every tool is at its latest version, and mise takes one as soon as it is out. A few come in a way of their own:

- htop is built by [conda-forge](https://conda-forge.org), since its makers publish only its source.
- [pi](https://github.com/earendil-works/pi), the coding agent, is an npm package. `npm install -g` would put it into the current version of Node, and the next version would not have it.
- Claude Code installed by mise does not update itself.

## Tests

`tests/mise_cli.rs` runs on Linux and macOS in a temporary home folder with a script in place of `mise`. To try the real one without touching your own tools, set `HOME` to a scratch folder.
