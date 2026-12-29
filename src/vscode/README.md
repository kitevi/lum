# VS Code Subcommand

`lum vscode install` gives VS Code Ctagapult, a small extension of lum's own that has Ctrl+click go to definitions. It needs no language server and keeps no index. Why it works this way is in ADR-0052.

## CLI Shape

```sh
lum vscode install [--dry-run]
```

`install` installs the extension where it is missing or not the one this lum has, so a second run changes nothing. `--dry-run` says what it would do. VS Code's `code` has to be on `PATH`.

Open windows take a new extension up at once, but keep the old version of an updated one until they are reloaded. `code --uninstall-extension kitevi.ctagapult` takes it out again.

## What It Needs

`rg` ([ripgrep](https://github.com/BurntSushi/ripgrep)) and `ctags` ([Universal Ctags](https://ctags.io)) on `PATH`. lum installs neither of them for it. When a Ctrl+click needs one that is missing, VS Code shows a message that names it.

- Universal Ctags is `ctags` on Arch Linux and `universal-ctags` in Homebrew. macOS has a `ctags` of its own, which is another program and counts as missing.
- `lum homebrew install` uninstalls what is not on [its list](../homebrew/README.md), Universal Ctags included.

## What It Does

Ctrl+click, `F12`, Peek Definition and `gd` of the Vim extension all ask it.

- **A variable or a parameter** leads to the nearest declaration above it that is still in scope. Regular expressions find it in the file itself, so this works without `rg` and `ctags`.
- **Anything else**, such as a function, a type, a field or a constant: ripgrep finds the files with the word in them, and ctags parses only those.
- **Of several definitions with that name**, what stands around the word decides. For `a.close()` that is the type `a` is declared with, and that it is a call. After that, a definition in the same file wins over one in the same folder, and that one over the rest. Where several are left, VS Code lists them.
- **A Rust module** leads to its file, from `mod word;` as well as from a `use`.
- **It searches the Git repository the file is in**, whichever folder is open, or the open folder if there is none. It takes files with the same extension, and for JSP also Java and JavaScript.

## What It Does Not Do

- It knows the type of a variable only from its declaration, and nothing of what a call returns. `a.b().close()` goes by the name alone, so VS Code may list every `close` there is.
- It does not look into libraries. Their names lead nowhere, or to something in the repository that has the same name.
- It does not find references.
- It leaves JavaScript and TypeScript to VS Code, which has their language server built in.
- In a language ctags does not know, such as Blood, it finds only variables.

## Changing It

`ctagapult/` is the extension: one file of plain JavaScript, with nothing to build or download. This opens a window that has it straight from the folder:

```sh
code --extensionDevelopmentPath="$PWD/src/vscode/ctagapult" .
```

Then run `cargo local-install` and `lum vscode install`. lum makes the version from the files, so that any change is another version, and puts it where `package.json` has 0.0.0.

## Tests

`tests/vscode_cli.rs` has a stand-in for `code` and covers what lum gives to it. Nothing covers what the extension finds: try a change of that in a window.
