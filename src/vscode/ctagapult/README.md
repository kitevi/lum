# Ctagapult

Ctrl+click to definitions in VS Code, and from a definition on to its implementations or uses, without a language server or an index. Ctagapult uses [ripgrep](https://github.com/BurntSushi/ripgrep) to find the files with a name in them and [Universal Ctags](https://ctags.io) to parse only those.

Ctagapult comes with [lum](https://github.com/kitevi/lum) and is installed by `lum vscode install ctagapult`.

## What It Needs

`rg` ([ripgrep](https://github.com/BurntSushi/ripgrep)) and `ctags` ([Universal Ctags](https://ctags.io)) on `PATH`. Ctagapult does not install either of them. `lum mise install` installs `rg` everywhere and Universal Ctags on Linux and macOS; on Windows install Universal Ctags yourself. When a Ctrl+click needs one that is missing, VS Code shows a message that names it.

- Universal Ctags is `ctags`; in Homebrew it is `universal-ctags`. macOS has a `ctags` of its own, which is another program and counts as missing.

## What It Does

Ctrl+click, `F12`, Peek Definition and `gd` of the Vim extension all ask it.

- **A variable or a parameter** leads to the nearest declaration above it that is still in scope. Regular expressions find it in the file itself, so this works without `rg` and `ctags`.
- **Anything else**, such as a function, a type, a field or a constant: ripgrep finds the files with the word in them, and ctags parses only those.
- **Of several definitions with that name**, what stands around the word decides. For `a.close()` that is the type `a` is declared with, and that it is a call. After that, a definition in the same file wins over one in the same folder, and that one over the rest. Where several are left, those in a file or folder that this file names, such as in an import, win. VS Code lists what still remains.
- **A definition itself** leads on to what implements or extends it, such as the `impl`s of a Rust trait, and a method of it to the same method there. Where there is nothing of the kind, it leads to its uses: straight to the only one, or to a list of them.
- **A Rust module** leads to its file, from `mod word;` as well as from a `use`.
- **Ctrl+hover** shows the comment above a definition and its first lines.
- **The old side of a diff** in VS Code's Source Control works too, and leads to the definition as it is now.
- **It searches the Git repository the file is in**, whichever folder is open, or the open folder if there is none. It takes the files that ripgrep counts as the same language, such as `.c` and `.h`.

## What It Does Not Do

- It knows the type of a variable only from its declaration, and nothing of what a call returns. `a.b().close()` goes by the name alone, so VS Code may list every `close` there is.
- It does not look into libraries. Their names lead nowhere, or to something in the repository that has the same name. A member of a type that the repository does not define leads nowhere.
- Uses go by the name alone, so comments and other things with that name are among them. Only those of a variable are exact, and they are looked for in its own file.
- Ctrl+click on a definition that has implementations does not show its uses. `Shift+F12` does, or Go to References in the right-click menu.
- It leaves JavaScript and TypeScript to VS Code, which has their language server built in.
- In a language ctags does not know, such as Blood or JSP, it finds at most variables, and with `Shift+F12` the uses of any name.

## Source

Ctagapult is part of [lum](https://github.com/kitevi/lum). Its source and issues live in [src/vscode/ctagapult](https://github.com/kitevi/lum/tree/main/src/vscode/ctagapult) and the [lum issue tracker](https://github.com/kitevi/lum/issues).
