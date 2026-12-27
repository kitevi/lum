# Homebrew Subcommand

`lum homebrew install` makes [Homebrew](https://brew.sh) match lum's list of apps and tools for a Mac, `config/Brewfile`. It installs what is missing, Homebrew itself included, and uninstalls everything else without asking. A second run changes nothing. macOS only; elsewhere it refuses to run. Why it works this way is in ADR-0051.

## CLI Shape

```sh
lum homebrew install [--dry-run]
```

`install` runs these one after the other and stops at the first that fails, so nothing is uninstalled unless the whole list is there:

1. Homebrew's own installer, where there is no `brew`. It says what it is about to do and asks for your password.
2. `brew analytics off`.
3. `brew bundle install --no-upgrade`. What is there already stays at its version; `upd` in [lum's zsh block](../zsh/README.md) updates it.
4. `brew bundle cleanup --force` for formulae, casks and taps.

`--dry-run` prints what Homebrew would install and uninstall, and changes nothing.

## What Is Uninstalled

Every formula, cask and tap that is not on the list and that nothing on it needs. An app keeps its settings and data, since lum does not have Homebrew `--zap` them. What did not come from Homebrew, such as an app from the App Store, stays.

Homebrew may quit an app to uninstall it, but never the terminal that lum runs in.

## Changing the List

Change `config/Brewfile`, run `cargo local-install`, then `lum homebrew install`. The list is public.

- What mise can install goes on [its list](../mise/README.md) instead, so that Linux and Windows have it too.
- Homebrew loads nothing from a tap other than its own unless it is told to trust it. `trusted: true` does that for the one app.

## Tests

`tests/homebrew_cli.rs` runs in a temporary home folder with a script in place of `brew`, so it shows which commands lum runs and not what Homebrew makes of the list. `--dry-run` shows that on your own Mac.
