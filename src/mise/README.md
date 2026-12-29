# mise

`lum mise` owns [mise](https://mise.jdx.dev) and everything in its global config. Lum's list is `config/config.toml`, with the runtimes and command-line tools it wants on every machine. It installs mise itself where it is missing, installs what is on the list, and uninstalls everything else without asking. A second install says it is up to date and runs nothing. It runs on Linux, macOS and Windows. Why it works this way is in [`CONTEXT.md`](../../CONTEXT.md).

## Commands

```sh
lum mise list
lum mise config
lum mise status
lum mise install [--dry-run]
lum mise update [--dry-run]
lum mise uninstall [--dry-run]
```

- `list` prints the tools on lum's list. It reads nothing outside lum.
- `config` prints `config/config.toml` as it is, without changing anything.
- `status` shows the state and what an install would change.
- `install` does this in order and stops at the first step that fails:
  1. If `mise` is not there, it runs mise's official installer. On Linux and macOS that puts it in `~/.local/bin/mise`; on Windows, `~/.local/bin/mise.exe`.
  2. mise's config folder gets the list, and everything else in it is deleted. The code is that of [mpv's and Tern's](../dotfiles/README.md). The folder is `$MISE_CONFIG_DIR`, else `mise` in `$XDG_CONFIG_HOME` or `~/.config`, on Windows too.
  3. `mise install` installs what is missing. What is there already stays at its version.
  4. `mise prune` uninstalls what is not on the list.
- `update` asks mise whether anything on the list is missing or outdated, then runs only the steps that are needed: `mise install`, `mise upgrade` and `mise prune`. `upd` in [lum's zsh block](../zsh/README.md) still runs all three.
- `status` and `--dry-run` print the plan and what each mise step would do, and change nothing. With no mise installed, a dry run shows that mise and the list would be installed.
- `list` is offline. It says `outdated` when the list differs, something on it is missing, or something not on it would be pruned.
- `uninstall` deletes the list and has mise uninstall what was on it. It refuses when the list is not lum's.

`status` and `update` ask mise with its JSON output (`ls --global --missing --json`, `--prunable` and `--outdated`). A dry run shows mise the list in a temporary config folder when lum's is not in place yet.

## What Is Uninstalled

Every tool and version that is not on the list, those that `mise use -g` added included. Two kinds stay: a version that a project asks for in its own `mise.toml`, if mise has been used there, and one that is running.

## Changing the List

Change `config/config.toml`, run `cargo local-install`, then `lum mise install`. The list is public. `os` keeps a tool to the systems that have it.

Every tool is at its latest version, and mise takes one as soon as it is out. A few come in a way of their own:

- htop is built by [conda-forge](https://conda-forge.org), since its makers publish only its source.
- [pi](https://github.com/earendil-works/pi), the coding agent, is an npm package. `npm install -g` would put it into the current version of Node, and the next version would not have it.
- Claude Code installed by mise does not update itself.
- Ruby and [Fontist](https://fontist.org) (`ruby` and `gem:fontist`), which Tern's setup and `lum font` use to install DMCA Sans Serif.
- Blood's compiler (`blood`), whose VS Code syntax highlighting is installed by `lum vscode install blood`.
- bash, ffmpeg and Universal Ctags are conda-forge packages (`conda:bash`, `conda:ffmpeg`, `conda:universal-ctags`). bash and Universal Ctags are Linux and macOS only; ffmpeg is on every system, with ffplay for `lum radio`.
- mpv is not on the list: conda-forge's build has no Lua, yt-dlp or windowing support (and disables Cocoa). Linux takes mpv from the system package manager; on macOS `lum homebrew install` provides it.
- Python (`python`), which mpv's SponsorBlock script uses as `python3`; `lum configuration install mpv` sets that up.
- yt-dlp, the standalone GitHub release binary, which `lum yt` runs.

## Tests

`tests/mise_cli.rs` runs on Linux and macOS in a temporary home folder with a script in place of `mise` that answers its JSON queries, and a script in place of `curl` for the installer. To try the real one without touching your own tools, set `HOME` to a scratch folder.
