# mpv and Tern

`lum dotfiles install mpv tern` keeps the configuration of [mpv](https://mpv.io) and [Tern](https://stencil.so/tern) exactly as lum has it. After it the app's config folder holds lum's configuration and no other: what differs is replaced and what lum does not have is deleted, whoever put it there. What was there before makes no difference. Others' scripts come from GitHub, and every install brings their newest commits; until there is a newer one, another run changes nothing (ADR-0049).

It does not install the apps, and says so when one is not on `PATH`; on a Mac `lum dotfiles install homebrew` does. [mise](../mise/README.md)'s config folder is kept with the same code. [zsh](../zsh/README.md)'s files are not, since they are not all lum's.

What lum has for each app, and why, is in the app's own README:

- [`mpv/README.md`](mpv/README.md): settings, keys and scripts, on Linux and macOS
- [`tern/README.md`](tern/README.md): settings, a theme, plugins and a font, on Linux, macOS and Windows

## What the Commands Do

The commands are those of [`lum dotfiles`](../items/README.md).

- `install` fetches the newest commit of each script, and changes nothing when that fails. Then it deletes what is not lum's, writes the files that are missing or differ, has a running app take them over, and installs the app's font. At the end it names what is left to do, such as a program to install or `tern restart`.
- `update` does the same, but only where the configuration is lum's already. It brings the newest scripts, and lum's own files as this lum has them. A change to those needs a newer lum first.
- `--dry-run` fetches the scripts too, and prints what would be deleted, installed and updated.
- `status` prints the config folder, the programs the setup needs, how each part stands and what an install would delete. It goes by the newest commits, so it fetches the scripts as well. One that it cannot fetch is `unknown`, and what lies in its place is not mentioned.
- `list` fetches nothing. There a configuration is `outdated` when one of lum's own files differs, when a script or the font is missing, or when there is something that is not lum's.
- `uninstall` deletes the whole configuration, lum's or not, so that the app starts with its defaults. The font stays.

## What Is lum's

A path in the config folder is either configuration, and then it is lum's, or something the app keeps there for itself, such as history and sessions, which lum never touches or mentions. `is_config` of the app tells them apart.

There is no copy of what was there and no record of what lum installed: lum compares the folder with what should be in it. It knows a configuration as its own by a text in one of the files, the `mark` of the `App`. One without that is `unmanaged`, and only an `install` or an `uninstall` that names it touches it.

- A link is deleted and not followed, so what it leads to stays as it is. Only the config folder itself may be a link: lum works in the folder behind it.
- Variables such as `$MPV_HOME` can name any folder. lum refuses one that holds the home folder, `~/.config` or lum's own config folder.
- A JSON file counts by what it says, since Tern writes its settings anew with every change. `status` and `--dry-run` list what an install would change in it. They name a setting lum does not have and leave out its value, which can be a secret.

## Parts

An `App` in `catalog.rs` has parts, which are installed in order and shown one by one. The files of a part come from one of two sources:

- `BuiltIn`: files of the app's `config/`, which lie there as in the config folder and are built into lum.
- `Repository`: files of a GitHub repository at the newest commit of its default branch. It maps a folder, with everything in it, or a single file, which may go to several places. lum takes plain files from GitHub's archive of the commit, and nothing else: no links, and no file that the app keeps for itself.

When upstream moves a file, the install fails and names it, and the folder stays as it is until the part has the new path.

## Changing a Setup

Change the app's `config/`, run `cargo local-install`, then `lum dotfiles install <app>`. What you take out of `config/` is deleted from each machine with its next install. Whatever is in it is public.

A new file also goes into a part. A new app is a folder like `mpv/`, with an `App` in its `mod.rs`, a `config/` and a README, and an entry in `APPS` in `catalog.rs`. It exists only on the `systems` it names, as mpv does on Linux and macOS. Its `mark` must never change, or lum no longer knows what an older one installed.

## Tests

`tests/dotfiles_cli.rs` runs on Linux and macOS without network access or any of the apps. It compares whole folders, so it also fails when a file in `config/` is in no part.

- `HOME`, the XDG variables and those of the apps, such as `MPV_HOME`, keep everything in a temporary folder.
- `LUM_DOTFILES_TEST_ARCHIVE_<NAME>`, for example `..._MPV_SPONSORBLOCK` for `po5/mpv_sponsorblock`, names a file to take in place of GitHub's archive.
- `LUM_FONT_TEST_ARTIFACT_DMCA_SANS_SERIF` (see `src/fonts/README.md`) names a file that does not exist, and `sh` stands in for `tern`.

What the apps make of the files has no test. To try that without touching your own setup, point the app's variable at a scratch folder.
