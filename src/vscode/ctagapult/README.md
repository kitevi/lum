# Ctagapult

Ctrl+click to definitions in VS Code without a language server or an index. Ctagapult uses [ripgrep](https://github.com/BurntSushi/ripgrep) to find the files with a name in them and [Universal Ctags](https://ctags.io) to parse only those.

Ctagapult comes with [lum](https://github.com/kitevi/lum) and is installed by `lum vscode install ctagapult`.

## What It Needs

`rg` ([ripgrep](https://github.com/BurntSushi/ripgrep)) and `ctags` ([Universal Ctags](https://ctags.io)) on `PATH`. Ctagapult does not install either of them. `lum mise install` installs `rg` everywhere and Universal Ctags on Linux and macOS; on Windows install Universal Ctags yourself. When a Ctrl+click needs one that is missing, VS Code shows a message that names it.

- Universal Ctags is `ctags`; in Homebrew it is `universal-ctags`. macOS has a `ctags` of its own, which is another program and counts as missing.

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

## Source

Ctagapult is part of [lum](https://github.com/kitevi/lum). Its source and issues live in [src/vscode/ctagapult](https://github.com/kitevi/lum/tree/main/src/vscode/ctagapult) and the [lum issue tracker](https://github.com/kitevi/lum/issues).
