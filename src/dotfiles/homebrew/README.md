# Homebrew's Configuration

`lum dotfiles install homebrew` gives [Homebrew](https://brew.sh) the list of a Mac's apps and tools, the Brewfile, and turns its analytics off. macOS only. How the command works is in [`../README.md`](../README.md).

lum only writes the list and never runs `brew`. These act on it:

```sh
brew bundle check --global --verbose   # what is missing
brew bundle install --global           # install it, and upgrade the rest
brew bundle cleanup --global           # uninstall what is not on the list; asks first
```

## Config Folder

`$XDG_CONFIG_HOME/homebrew`, else `~/.homebrew`. Configuration is what brew reads there: `Brewfile`, `brew.env`, `livecheck_watchlist.txt` and `services/`. `trust.json`, the taps it may take code from, is brew's own and stays.

## Changing the List

`config/Brewfile` is what `brew bundle dump` writes, so it has no comments and is not edited by hand. Install or uninstall something with `brew`, then run this in lum's repository:

```sh
brew bundle dump --force --file=src/dotfiles/homebrew/config/Brewfile
cargo local-install
lum dotfiles install homebrew
```

`config/brew.env` keeps descriptions out of it, and what other package managers installed, VS Code's extensions included.
