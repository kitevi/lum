# Homebrew, mise, zsh and macOS Have Commands of Their Own

## Status

Accepted. Builds on ADR-0034, which shapes the commands. Replaces ADR-0050, which is gone: it made Homebrew, mise and zsh apps of `lum dotfiles`. ADR-0049 goes on for mpv and Tern.

## Context

A folder of dotfiles, `~/.bio`, once set a Mac up. A script in it installed Homebrew and what was on the Brewfile, uninstalled what was not, had mise install its tools, and set the keyboard and the mouse. The folder was in no repository, and `lum backup` carried it between machines.

ADR-0050 moved its files into `lum dotfiles`, as three more apps whose whole configuration is lum's. That had two faults:

- **lum wrote lists and ran nothing.** A new Mac took five steps by hand, with eight lines of `defaults` to paste.
- **The rule did not suit zsh.** Its files lie in the home folder, and the user and installers add lines to them, which each install deleted.

## Decision

- **Each has commands of its own**: `lum homebrew install`, `lum mise install`, `lum zsh install`, and `keyboard`, `mouse` and `rosetta` of `lum macos`. A machine gets the ones it should have, and one that fails can be run again by itself. No command runs them all: a new Mac takes a few lines, which lum's README has.
- **They do the work and not only write the files.** They run Homebrew's installer, `brew bundle`, `mise install` and `defaults`. That takes minutes, needs the network and can ask for a password, but it is what setting a machine up is.
- **Homebrew and mise match lum's lists exactly.** An install adds what is missing and uninstalls the rest without asking, as the script did. So machines end up the same whatever was on them, and what goes from a list goes from each machine. There is nothing to pick by name. `--dry-run` says beforehand what would go, and an install that fails uninstalls nothing.
- **zsh's files are shared.** lum has a marked block in each, and the rest is the user's. The block goes first, so that what comes after it wins.
- **There is no record, no `status` and no `uninstall`.** lum compares what is there with what should be, and `--dry-run` shows it.
- **lum writes the blocks and macOS's settings itself.** `mise bootstrap` can do both from mise's configuration, in about as much code. But then both would need mise first, a dry run on a new Mac would have nothing to run, and mise puts a new block last, where it would win over the user's lines.
- **What mise can install comes from mise**, so that every OS gets it from one list. Homebrew has the apps for a Mac, mise itself, and three tools: mpv, whose build in mise has no GPU output on macOS; yt-dlp, which comes with mpv there, as ffmpeg does; and bash, of which mise has only an older version.
- **mise installs pi.** `npm install -g` put it into one version of Node, and each new one needed it again.
- **The lists go from lum to the machine**, never back. `brew bundle dump` would put whatever is installed on the list.
- **Homebrew and mise, not Nix.** nixpkgs has no Music Decoy, OnyX, Whisky, WindowHop or Tern, so Homebrew would have to stay, and nix-darwin does not install that. Nix does not run on Windows. On a Mac its installer adds a volume, a daemon and users of its own. What it is good at, the same versions on every machine, is not wanted here: every tool is to be the newest.
- **`lum backup` keeps only `roms`**, and **`cargo local-install` puts lum into `~/.local/bin`**, which lum's block has on `PATH`. Both had `~/.bio` built in.

## Consequences

- What someone adds with `brew install` or `mise use -g` is gone after the next install. To stay, it goes on a list in lum, and then every machine gets it.
- No list can differ between two Macs.
- A line after zsh's block can undo what the block does, and lum does not say so. On two machines the same block can therefore end in different shells.
- zsh's block starts lum. `lum zsh install` therefore puts a copy into `~/.local/bin` where there is none, and leaves one that is there alone, since it may be newer.
- Files that lum wrote as a whole under ADR-0050 count as the user's now. `~/.zprofile` and `~/.zshrc` have to be deleted once, or what they hold comes after the block and wins over it. The ones in `~/.homebrew` do no harm, but lum no longer uses them.
- The list of a Mac's apps is as public as lum's repository.
- lum no longer restores a `bio` archive. It is an ordinary `.tar.gz`, to download from `https://isrv.nl/d/<code>` as long as the host keeps it. lum leaves `~/.bio` itself, and what links into it, to the user.
