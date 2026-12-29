# Packages and Dotfiles

## Status

Accepted. Builds on ADR-0034, which shapes the commands. Replaces the groups `apps`, `tools`, `fonts`, `vscode`, `homebrew`, `mise`, `zsh` and `macos`. Older ADRs still name them, and what those decided about each thing lum installs goes on. ADR-0051, which gave Homebrew, mise, zsh and macOS commands of their own, is gone, and what holds of it is in here.

## Context

Whatever lum learned to install came with a group of its own. In the end there were nine, with 27 commands, and most of them were for one or two things.

- **One had to know what kind of thing it is.** Ctagapult was under `vscode`, and Blood's VS Code extension under `tools`.
- **Nothing showed all of it**, and five of the nine could not say what was installed.
- **One word did different things.** `install` failed for an app, a tool or a font that was there already, and was safe to repeat for everything else. `sync` installed every app or tool lum has, wanted or not.
- **Nothing said how much of it is lum's.** An install of mpv's configuration deletes what the user has there, and one of zsh's leaves it alone.

## Decision

- **There are two groups.** `lum packages` is what lum installs itself: apps, extensions, fonts and tools. `lum dotfiles` is its setup for what comes from elsewhere: mpv, Tern, zsh, mise, Homebrew and macOS. Both have the same five commands: `list`, `status`, `install`, `update` and `uninstall`.
- **`lum dotfiles list` says how much is lum's.** *Full* means that nothing in it is the user's, so an install replaces, deletes or uninstalls whatever lum does not have. mpv, Tern, mise and Homebrew are full, as every package is. *Partial* means that lum has a part and leaves the rest alone: zsh's files and macOS's settings.
- **A category is shown and never typed.** It says what kind of thing a name is, and nobody has to know it for a command.
- **`install` is safe to repeat.** It installs what is missing and brings the rest up to date, so there is no `sync`.
- **`update` installs nothing new.** `lum packages update` without a name goes through what lum has installed on this machine. Dotfiles want a name, since an update of them can delete or uninstall what the user added.
- **`list` goes by the machine alone**, so it takes a moment and works without the network. Whether there is a newer release is for `status` and `update` to find out.
- **There is no common record.** Apps and tools keep theirs, for versions and checksums. For everything else lum looks at what is there, which no record can be wrong about.
- **Homebrew and mise match lum's lists exactly.** An install adds what is missing and uninstalls the rest without asking, so machines end up the same whatever was on them. One that fails uninstalls nothing. The lists go from lum to the machine, never back: `brew bundle dump` would put whatever is installed on the list.
- **What mise can install comes from mise**, so that every OS gets it from one list. Homebrew has the apps for a Mac, mise itself, and three tools: mpv, whose build in mise has no GPU output on macOS; yt-dlp, which comes with mpv there, as ffmpeg does; and bash, of which mise has only an older version.
- **zsh's files are shared**, since the user and installers add lines to them. lum has a marked block in each. It goes first, so that what comes after it wins.
- **lum writes the blocks and macOS's settings itself.** `mise bootstrap` can do both, in about as much code. But then both would need mise first, a dry run on a new Mac would have nothing to run, and mise puts a new block last, where it would win over the user's lines.
- **Homebrew and mise, not Nix.** nixpkgs has no Music Decoy, OnyX, Whisky, WindowHop or Tern, so Homebrew would have to stay. Nix does not run on Windows, and what it is good at, the same versions on every machine, is not wanted here: every tool is to be the newest.

## Consequences

- The old commands fail with exit 2, also in scripts and shell functions that ran them.
- Something new to install brings no command. It implements `Item` in `src/items/`, and most are an entry in a catalog.
- `outdated` in `list` leaves out a newer release, which only the network knows.
- What someone adds with `brew install` or `mise use -g` is gone after the next install. To stay, it goes on a list in lum, and then every machine gets it.
