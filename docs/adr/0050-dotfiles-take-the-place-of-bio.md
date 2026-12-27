# lum dotfiles Takes the Place of ~/.bio

## Status

Accepted. Builds on ADR-0049, and lets zsh share its folder, which that one refuses. Replaces ADR-0035, which is gone.

## Context

`~/.bio` held the rest of a machine's configuration: zsh's files, mise's list, the Brewfile and a setup script, with `lum` and two scripts of its own beside them. dotbot linked the files into place. The folder was in no repository. `lum backup` carried it between machines, and ran `brdump` first, so that the Brewfile in the archive named what was installed (ADR-0035).

That was a second way to do what `lum dotfiles` does, with the faults ADR-0049 had just removed. A machine had whatever was last restored to it, nothing showed what differed, and a change on one never reached the others. And nothing in it was private, so it did not need an archive: API keys are in `lum env`.

## Decision

- **Homebrew, mise and zsh are apps of `lum dotfiles`**, under the rule of ADR-0049. mise runs everywhere, zsh on Linux and macOS, and Homebrew's list is for Macs.
- **zsh shares its folder.** It reads its files in the home folder, and lum refuses a config folder that holds the home folder. Moving them takes `$ZDOTDIR`, set in `~/.zshenv`, which is again a file in the home folder. So an app can say that it shares its folder, and then `is_config` has to name each of its files. For zsh that is five, and a test keeps the rest of a home folder out.
- **lum writes the lists, and never runs `brew` or `mise`.** Installing takes minutes, needs the network and can ask for a password. lum names the command to run instead, when something changed.
- **The list goes from lum to the machine.** `brdump` wrote whatever was installed into the list before each backup, and `breset` made a machine follow it. `brew bundle` does both on its own, with `dump` and `cleanup`, but a dump now goes into lum's repository, where a change to the list can be seen and undone.
- **mise installs pi.** A zsh function ran `npm install -g` for it, which each new version of Node needed again.
- **`lum backup` keeps only `roms`**, and loses the command a target could run first, which only `bio` had.
- **`cargo local-install` puts lum into `~/.local/bin`**, and no longer looks for `~/.bio/bin`. lum's zsh has that folder on `PATH`.
- **lum writes files and nothing else.** What takes a command, once per Mac, is in the README: installing Homebrew and Rosetta, and macOS's settings for keyboard and mouse.

## Consequences

- What `brew` installed and the Brewfile does not have is uninstalled by the next `brew bundle cleanup --global`, not by lum.
- What installers add to zsh's files is gone with the next install.
- zsh starts lum, and finds it through lum's own `.zprofile`. After `lum dotfiles uninstall zsh` lum has to be called by its path.
- The list of a Mac's apps is as public as lum's repository.
- lum no longer restores a `bio` archive. It is an ordinary `.tar.gz`, to download from `https://isrv.nl/d/<code>` as long as the host keeps it.
- lum leaves `~/.bio` itself, and what else linked into it, to the user.
