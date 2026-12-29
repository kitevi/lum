# zsh

`lum setup install zsh` writes lum's block in zsh's two startup files: the environment, the editor, the prompt and a few shortcuts. The rest of both files is yours. It is listed on every platform; outside Linux and macOS it is `unavailable`. Why it works this way is in [`CONTEXT.md`](../../CONTEXT.md).

The commands are those of [`lum setup`](../items/README.md). `install` writes the block where it is missing or differs, so a second run changes nothing, and `uninstall` takes it out. Without `zsh` on `PATH`, `install` and `update` fail before changing anything, `list` and `status` say `unavailable`, and `uninstall` still removes the block.

## What Is lum's

In `.zprofile` and `.zshrc`, which are in `$ZDOTDIR` or else the home folder, only what is between these two lines is lum's:

```sh
# >>> lum >>>
# <<< lum <<<
```

- A new block goes first, so that what you or an installer have after it can change what it sets. You can move it: lum writes it anew where it is.
- When a file has only one of the two lines, lum changes neither file, for you to fix it.
- A file that is a link is changed where it leads to.
- Without the blocks `~/.local/bin` is no longer on `PATH`, unless something else puts it there.

## The Blocks

| Block in | Holds |
| --- | --- |
| `.zprofile` | the environment: Homebrew on a Mac, `~/.local/bin`, mise, Go's folders and experiments, and npm without install scripts |
| `.zshrc` | what is for typing: editor, vi's keys, prompt and shortcuts, then `lum env init` for API keys, lum's tools and completion |

Only a login shell reads `.zprofile`, so the block in `.zshrc` reads it in the others, your part of it included.

- `vi`, `vim` and `nvim` open VS Code and return at once. `$EDITOR` waits until the file is closed, as Git needs. Where `code` is not on `PATH`, all of them mean the first of `nvim`, `vim` and `vi` that is there.
- `upd` updates everything from Homebrew and mise, and empties Homebrew's cache.
- `pi update` updates pi's packages too. mise installs pi, so `PI_SELF_UPDATE_COMMAND` has pi update itself through mise.
- `ssh` says to servers that the terminal is `xterm-256color`, since few of them know others by name.
- `e` exits.

[Starship](https://starship.rs) draws the prompt and is on [mise's list](../mise/README.md). The block does without whatever is not installed, but for lum itself: where there is none in `~/.local/bin` or on `PATH`, `install` puts a copy of the one that is running into `~/.local/bin`.

## Go

`GOEXPERIMENT` turns on six experiments of Go. Three of them, `greenteagc`, `randomizedheapbase64` and `sizespecializedmalloc`, are on by default in Go 1.27. When a later Go drops one, every `go` command fails with `unknown GOEXPERIMENT`. Take the name out of `config/.zprofile` then, or put `unset GOEXPERIMENT` after the block.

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

## Changing the Blocks

`config/.zprofile` and `config/.zshrc` are the blocks without their markers. Change them, run `cargo local-install`, then `lum setup install zsh`. They are public: what only one machine should have goes into your part of the file, and an API key into `lum env`.

## Tests

`tests/zsh_cli.rs` runs in a temporary home folder. Where zsh is installed it also has the real one say which editor the block picks. To try the rest, run `lum setup install zsh` and `zsh -l` with `HOME` set to a scratch folder and `ZDOTDIR` unset.
