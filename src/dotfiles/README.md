# Dotfiles Subcommand

`lum dotfiles` keeps the configuration of [Homebrew](https://brew.sh), [mise](https://mise.jdx.dev), [mpv](https://mpv.io), [Tern](https://stencil.so/tern) and zsh exactly as lum has it. After `lum dotfiles install <app>` the app's config folder holds lum's configuration and no other: what differs is replaced and what lum does not have is deleted, whoever put it there. What was there before makes no difference. Others' scripts come from GitHub, and every install brings their newest commits; until there is a newer one, another run changes nothing (ADR-0049).

It does not install the apps, and says so when one is not on `PATH`. What lum has for each, and why, is in the app's own README:

- [`homebrew/README.md`](homebrew/README.md): the list of a Mac's apps and tools, on macOS
- [`mise/README.md`](mise/README.md): the list of runtimes and command-line tools, on Linux, macOS and Windows
- [`mpv/README.md`](mpv/README.md): settings, keys and scripts, on Linux and macOS
- [`tern/README.md`](tern/README.md): settings, a theme, plugins and a font, on Linux, macOS and Windows
- [`zsh/README.md`](zsh/README.md): environment, editor, prompt and shortcuts, on Linux and macOS

## CLI Shape

```sh
lum dotfiles install <app> [--dry-run]
lum dotfiles status [<app>]
lum dotfiles uninstall <app>
lum dotfiles config-path <app>
```

- `install` fetches the newest commit of each script, and changes nothing when that fails. Then it deletes what is not lum's, writes the files that are missing or differ, has a running app take them over, and installs the app's font. When something changed, it names what is left to do, such as `mise install`, which lum never runs itself.
- `--dry-run` fetches the scripts too, prints what an install would delete, install and update, and changes nothing.
- `status` says of every app whether its configuration is `installed`, `outdated` or `not installed`. With a name it prints the config folder, the programs the setup needs, how each part stands and what an install would delete. It goes by the newest commits, so it fetches the scripts as well. One that it cannot fetch is `unknown`, and what lies in its place is not mentioned. `status` exits 0 whatever it finds.
- `uninstall` deletes the whole configuration, lum's or not, so that the app starts with its defaults. The font stays.
- `config-path` prints the config folder.

There is no `update`, since every `install` is one: it brings the newest scripts, and lum's own files as this lum has them. A change to those needs a newer lum first.

## What Is lum's

A path in the config folder is either configuration, and then it is lum's, or something the app keeps there for itself, such as history and sessions, which lum never touches or mentions. `is_config` of the app tells them apart.

There is no `--force`, no copy of what was there and no record of what lum installed: lum compares the folder with what should be in it.

- A link is deleted and not followed, so what it leads to stays as it is. Only the config folder itself may be a link: lum works in the folder behind it.
- Variables such as `$MPV_HOME` can name any folder. lum refuses one that holds the home folder, `~/.config` or lum's own config folder. zsh is the exception, since it reads its files in the home folder: its `App` has `shares_folder`, and its `is_config` names each file (ADR-0050).
- A JSON file counts by what it says, since Tern writes its settings anew with every change. `status` and `--dry-run` list what an install would change in it. They name a setting lum does not have and leave out its value, which can be a secret.

## Parts

An `App` in `catalog.rs` has parts, which are installed in order and shown one by one. The files of a part come from one of two sources:

- `BuiltIn`: files of the app's `config/`, which lie there as in the config folder and are built into lum.
- `Repository`: files of a GitHub repository at the newest commit of its default branch. It maps a folder, with everything in it, or a single file, which may go to several places. lum takes plain files from GitHub's archive of the commit, and nothing else: no links, and no file that the app keeps for itself.

When upstream moves a file, the install fails and names it, and the folder stays as it is until the part has the new path.

## Changing a Setup

Change the app's `config/`, run `cargo local-install`, then `lum dotfiles install <app>`. What you take out of `config/` is deleted from each machine with its next install. Whatever is in it is public.

A new file also goes into a part. A new app is a folder like `mpv/`, with an `App` in its `mod.rs`, a `config/` and a README, and an entry in `APPS` in `catalog.rs`. It exists only on the `systems` it names, as Homebrew does on macOS.

## Tests

`tests/dotfiles_cli.rs` runs on Linux and macOS without network access or any of the apps. It compares whole folders, so it also fails when a file in `config/` is in no part.

- `HOME`, the XDG variables and those of the apps, such as `MPV_HOME`, keep everything in a temporary folder.
- `LUM_DOTFILES_TEST_ARCHIVE_<NAME>`, for example `..._MPV_SPONSORBLOCK` for `po5/mpv_sponsorblock`, names a file to take in place of GitHub's archive.
- `LUM_FONT_TEST_ARTIFACT_DMCA_SANS_SERIF` (see `src/fonts/README.md`) names a file that does not exist, and `sh` stands in for `tern`.

What the apps make of the files has no test, but for the editor zsh picks. To try that without touching your own setup, point the app's variable at a scratch folder.
