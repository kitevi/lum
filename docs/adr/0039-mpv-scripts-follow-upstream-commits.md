# lum mpv Installs Scripts at Their Newest Commit

## Status

Accepted. Builds on ADR-0026 and ADR-0027, which own settings line by line, and on ADR-0034, which shapes the commands. ADR-0041 dropped the helper, so lum takes nothing from a release.

## Context

mpv's setup was a folder in `~/.config/mpv` kept by hand: uosc and thumbfast put there by a shell script that also built uosc's helper with Go, next to `mpv.conf`, `input.conf` and uosc's options. Making it work on macOS as well as Linux, and easy to extend with more Lua scripts, meant either a repository of dotfiles, with symlinks, per-OS includes and vendored or submoduled copies of upstream code, or teaching lum to do it.

## Decision

- **`lum mpv` sets mpv up; there is no dotfiles repository and no vendored code.** Upstream code is fetched when it is installed and kept nowhere else. Settings are lines in the user's own files (ADR-0026, ADR-0027), so the rest of those files stays the user's. mpv itself comes from the package manager; lum only says so when it is not on `PATH`.
- **Scripts follow the newest commit of upstream's default branch, not its releases.** Releases are cut less often than commits land. `status` shows the installed and the newest commit and `update` moves to it. Nothing is pinned, so an update can take a commit upstream has not finished.
- **A commit is fetched as GitHub's archive of it**, found through the commits API, and not with `git clone`: no `git` is needed, no repository stays on disk, and lum unpacks only the files the catalog maps. `SCRIPTS` in `src/mpv/catalog.rs` says what each script takes and where it goes; adding a script is adding an entry.
- **The helper is the exception.** uosc's helper, ziggy, which it calls for subtitle search, downloads and the clipboard, is built for releases only. lum takes it from the newest release's zip, separately from the commit, and only for an OS and CPU upstream builds it for. uosc runs without it. The macOS build is for Intel, so Apple silicon runs it under Rosetta.
- **lum owns the files it installed, one by one.** `mpv-state.json` lists them with the commit. An update replaces them, deletes those upstream dropped and the folders that leaves empty, and touches nothing else, so a script the user adds beside lum's stays. A file in the way that lum did not install fails the command, unless it is byte for byte what lum would write or `--force` is given. That is how lum takes over an existing setup.
- **`install` can be run again.** It installs what is not installed, restores what went missing, offline when there is nothing to fetch, and puts the settings back. Elsewhere `install` fails on something already installed and `sync` is the repeatable command; mpv has one setup, so `install` is it, and `update` moves what is installed to the newest. Both take `--dry-run`, because they write into a folder the user edits too: it fetches and checks what a run would, and writes nothing there.
- **Linux and macOS.** mpv reads `$MPV_HOME`, else `mpv` in `$XDG_CONFIG_HOME` or `~/.config`, on macOS too. Hardware decoding is VAAPI on Linux and VideoToolbox on macOS, picked when lum is built.

## Consequences

- The settings editor gets two dialects, `mpv.conf` and `input.conf`, and a section named `""` for what comes before the first `[profile]`. A missing global option goes after the last global entry, never into a profile.
- lum never removes a line. `vo=gpu-next`, which mpv 0.42 uses by default, is not owned, and an existing line stays until the user deletes it.
- An update replaces edits made to a file lum installed. Changes belong in files of the user's own.
- The GitHub API allows 60 requests an hour without a token. `status`, `update` and a first `install` make three.
- When upstream moves a file a script takes, `update` fails naming it and leaves the installed copy alone.
- The old `uosc-update.sh` and the Go build of the helper are not needed.
