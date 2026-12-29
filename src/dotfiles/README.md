# mpv and Tern

`lum configuration install mpv tern` keeps the configuration of [mpv](https://mpv.io) and [Tern](https://stencil.so/tern) exactly as lum has it. After it the app's config folder holds lum's configuration and no other: what differs is replaced and what lum does not have is deleted, whoever put it there. What was there before makes no difference. Others' scripts come from GitHub, and every install brings their newest commits; until there is a newer one, another run changes nothing. Tern's plugins are installed and removed through Tern's own `tern plugin` commands, so Tern loads, orders and reloads them itself.

It does not install the apps. When one is not on `PATH`, `install` and `update` fail before changing anything, `list` and `status` say `unavailable`, and `uninstall` still removes the configuration; `lum mise install` installs ffmpeg and Python 3, on Linux the package manager provides mpv, and on a Mac `lum homebrew install` installs mpv and Tern. [mise](../mise/README.md)'s and [Homebrew](../homebrew/README.md)'s config folders are kept with the same code. [zsh](../zsh/README.md)'s files are not, since they are not all lum's.

What lum has for each app, and why, is in the app's own README:

- [`mpv/README.md`](mpv/README.md): settings, keys and scripts, on Linux and macOS
- [`tern/README.md`](tern/README.md): settings, a theme, plugins and a font, on Linux, macOS and Windows

## What the Commands Do

The commands are those of [`lum configuration`](../items/README.md).

- `install` fetches the newest commit of each script, and changes nothing when that fails. Then it deletes what is not lum's, writes the files that are missing or differ, installs or reinstalls the app's plugins through the app, has a running app take them over, and installs the app's font. At the end it names what is left to do, such as `tern restart` or an optional program to install.
- `update` does the same, but only where the configuration is lum's already. It brings the newest scripts, and lum's own files as this lum has them. A change to those needs a newer lum first.
- `--dry-run` fetches the scripts too, and prints what would be deleted, installed and updated.
- `status` prints the config folder, the programs the setup needs, how each part and plugin stands and what an install would delete. It goes by the newest commits, so it fetches the scripts as well. One that it cannot fetch is `unknown`, and what lies in its place is not mentioned.
- `list` fetches nothing. There a configuration is `outdated` when one of lum's own files differs, when a path lum maps is missing, when a plugin is missing or differs, or when there is something that is not lum's. A file deleted inside a mapped folder is only found by `status` or an install.
- `uninstall` deletes the whole configuration, lum's or not, so that the app starts with its defaults. Plugins go through the app's own removal command when the app is there, and are deleted directly when it is gone. The font stays; `lum font` installs it again if it is removed.

## What Is lum's

A path in the config folder is either configuration, and then it is lum's, or something the app keeps there for itself, such as history and sessions, which lum never touches or mentions. `is_config` of the app tells them apart. Tern's `plugins` folder is left to Tern's plugin command line; lum compares and manages its packages through Tern.

There is no copy of what was there and no record of what lum installed: lum compares the folder with what should be in it. It knows a configuration as its own by a text in one of the files, the `mark` of the `App`. One without that is `unmanaged`, and only an `install` or an `uninstall` that names it touches it. Tern's mark is in its theme, and the old plugin manifest mark still counts.

- A link is deleted and not followed, so what it leads to stays as it is. Only the config folder itself may be a link: lum works in the folder behind it.
- Variables such as `$MPV_HOME` can name any folder. lum refuses one that holds the home folder, `~/.config` or lum's own config folder.
- A JSON file counts by what it says, since Tern writes its settings anew with every change. `status` and `--dry-run` list what an install would change in it. They name a setting lum does not have and leave out its value, which can be a secret.

## Parts and Plugins

An `App` in `catalog.rs` has parts, which are installed in order and shown one by one. The files of a part come from one of two sources:

- `BuiltIn`: files of the app's `config/`, which lie there as in the config folder and are built into lum.
- `Repository`: files of a GitHub repository at the newest commit of its default branch. It maps a folder, with everything in it, or a single file, which may go to several places. lum takes plain files from GitHub's archive of the commit, and nothing else: no links, and no file that the app keeps for itself.

When upstream moves a file, the install fails and names it, and the folder stays as it is until the part has the new path.

Tern's four plugins are `Plugin` entries in `tern/mod.rs` instead of parts. Each package is written to a temporary folder and installed with `tern plugin install <dir> --force`, which copies it into Tern's `plugins/<id>` and reloads Tern. `tern plugin list --json` tells which plugins Tern has; lum compares the installed files with its own to find drift. Extra plugins are removed with `tern plugin remove <id>`; stray files and links in the plugins folder are deleted directly. Tern's plugin loader, not lum, decides their order and reloads them.

## Changing a Configuration

Change the app's `config/`, run `cargo local-install`, then `lum configuration install <app>`. What you take out of `config/` is deleted from each machine with its next install. Whatever is in it is public.

A new file also goes into a part, or into a `Plugin` for a Tern plugin. A new app is a folder like `mpv/`, with an `App` in its `mod.rs`, a `config/` and a README, and an entry in `APPS` in `catalog.rs`. It is listed everywhere and `unavailable` on systems not in `systems`, as mpv is on Windows. Its `mark` must never change, or lum no longer knows what an older one installed.

## Tests

`tests/configuration_cli.rs` runs on Linux and macOS without network access or any of the apps. It compares whole folders, so it also fails when a file in `config/` is in no part.

- `HOME`, the XDG variables and those of the apps, such as `MPV_HOME`, keep everything in a temporary folder.
- `LUM_DOTFILES_TEST_ARCHIVE_<NAME>`, for example `..._MPV_SPONSORBLOCK` for `po5/mpv_sponsorblock`, names a file to take in place of GitHub's archive.
- `mise` is a script that answers Fontist's status and install commands, and `tern` is a script that answers `tern plugin list`, `install` and `remove`.

What the apps make of the files has no test. To try that without touching your own setup, point the app's variable at a scratch folder.
