# zsh's Configuration

`lum dotfiles install zsh` sets zsh up the same way on Linux and macOS: the environment, the editor, the prompt and a few shortcuts. How the command works is in [`../README.md`](../README.md).

macOS has zsh, and on Linux it comes from the package manager. [Starship](https://starship.rs) draws the prompt and [mise](../mise/README.md) brings the runtimes; lum names those that are not on `PATH`, and zsh starts without them.

## Config Folder

`$ZDOTDIR`, else the home folder, which is where zsh looks. There, zsh's files lie among everything else, so lum goes by their names: `.zshenv`, `.zprofile`, `.zshrc`, `.zlogin` and `.zlogout` are configuration, and nothing else in the folder is lum's to touch.

lum has two of the five and deletes the others. Installers like to add lines to these files, and the next install takes those out again: what should stay goes into `config/`, and an API key into `lum env`.

## Settings

| File | Holds |
| --- | --- |
| `.zprofile` | the environment: Homebrew on a Mac, `~/.local/bin`, mise, Go's folders, and npm without install scripts |
| `.zshrc` | what is for typing: editor, vi's keys, prompt and shortcuts, then `lum env init` for API keys, lum's tools and completion |

Only a login shell reads `.zprofile`, so `.zshrc` reads it in the others.

- `vi`, `vim` and `nvim` open VS Code and return at once. `$EDITOR` waits until the file is closed, as Git needs. Where `code` is not on `PATH`, all of them mean the first of `nvim`, `vim` and `vi` that is there.
- `upd` updates everything from Homebrew and mise, and empties Homebrew's cache.
- `pi update` updates pi's packages too. mise installs pi, so `PI_SELF_UPDATE_COMMAND` has pi update itself through mise.
- `e` exits.

`lum env init` runs lum, which therefore has to be on `PATH`: in `~/.local/bin`, where `cargo local-install` puts it. After `lum dotfiles uninstall zsh` that folder is no longer on `PATH`, and `~/.local/bin/lum dotfiles install zsh` brings it back.

### Go in VS Code

If VS Code does not take Go's folders over from the shell, its `settings.json` can name them:

```json
{
  "go.gopath": "${env:HOME}/.go",
  "go.toolsEnvVars": {
    "GOPATH": "${env:HOME}/.go",
    "GOBIN": "${env:HOME}/.go/bin",
    "GOMODCACHE": "${env:HOME}/.go/pkg/mod"
  }
}
```

## Tests

`tests/dotfiles_cli.rs` starts a real zsh, where there is one, to see which editor `.zshrc` picks. The rest has no test. Try it in a scratch folder: with `ZDOTDIR` pointing there, both `lum dotfiles install zsh` and `zsh -l` leave your own files alone.
