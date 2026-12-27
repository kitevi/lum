# mise's Configuration

`lum dotfiles install mise` gives [mise](https://mise.jdx.dev) the same list of runtimes and command-line tools on Linux, macOS and Windows. How the command works is in [`../README.md`](../README.md).

mise itself comes from the package manager, on a Mac with [lum's Brewfile](../homebrew/README.md). lum only writes the list. `mise install` installs what is new in it, and `mise upgrade` brings newer versions; `upd` in [lum's zsh](../zsh/README.md) does both.

## Config Folder

`$MISE_CONFIG_DIR`, else `mise` in `$XDG_CONFIG_HOME` or `~/.config`, on Windows too. mise keeps nothing for itself there, so everything in it is configuration, and an install deletes what lum does not have, such as `conf.d/` and `tasks/`. What a single project needs goes into a `mise.toml` in that project.

## Settings

All of it is in `config/config.toml`. Every tool is at its latest version, and mise takes one as soon as it is out.

To add a tool, run `mise use -g <tool>`. That changes the installed list, and the next `lum dotfiles install mise` undoes it unless the same line is in `config/config.toml` by then.

The [pi](https://github.com/earendil-works/pi) coding agent is on the list as an npm package. `npm install -g` would put it into the current version of Node, and the next version would not have it.
