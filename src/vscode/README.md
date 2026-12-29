# VS Code Extensions

`lum vscode` gives VS Code the extensions lum bundles:

| Name | Extension id | What it is |
| --- | --- | --- |
| `blood` | `anomalyco.blood` | Syntax highlighting and bracket rules for Blood, from upstream's TextMate extension (MIT) |
| `ctagapult` | `kitevi.ctagapult` | Ctrl+click to definitions without a language server, using ripgrep and Universal Ctags |

The commands are those of [`lum vscode`](../items/README.md). `install` without a name installs both extensions; `update` without a name updates those lum installed. `install` installs an extension where it is missing or not the one this lum has, so a second run changes nothing. VS Code's `code` has to be on `PATH`; without it, the extensions are `unavailable`.

VS Code is the record. Each `package.json` carries its real SemVer version, and lum appends SemVer build metadata with provenance and a hash of the bundled files:

- `ctagapult`: `1.0.0+sha<8 hex>`
- `blood`: `0.1.0+blood.0.0.26.sha<8 hex>`

Any change to a bundled file changes the hash and so the version. Build metadata is preserved by `code --list-extensions --show-versions`; SemVer ignores it for precedence, but lum compares the full string and installs with `--force`, so VS Code replaces the old copy.

Open windows take a new extension up at once, but keep the old version of an updated one until they are reloaded.

## Ctagapult

`ctagapult` is a small extension of lum's own that has Ctrl+click go to definitions. It needs no language server and keeps no index. Why it works this way is in [`CONTEXT.md`](../../CONTEXT.md).

### What It Needs

`rg` ([ripgrep](https://github.com/BurntSushi/ripgrep)) and `ctags` ([Universal Ctags](https://ctags.io)) on `PATH`. `lum mise install` installs `rg` everywhere and Universal Ctags on Linux and macOS; on Windows install Universal Ctags yourself. When a Ctrl+click needs one that is missing, VS Code shows a message that names it.

- Universal Ctags is `ctags`; in Homebrew it is `universal-ctags`. macOS has a `ctags` of its own, which is another program and counts as missing.
- `lum homebrew` holds only macOS casks; it no longer installs or removes command-line tools.

### What It Does

Ctrl+click, `F12`, Peek Definition and `gd` of the Vim extension all ask it.

- **A variable or a parameter** leads to the nearest declaration above it that is still in scope. Regular expressions find it in the file itself, so this works without `rg` and `ctags`.
- **Anything else**, such as a function, a type, a field or a constant: ripgrep finds the files with the word in them, and ctags parses only those.
- **Of several definitions with that name**, what stands around the word decides. For `a.close()` that is the type `a` is declared with, and that it is a call. After that, a definition in the same file wins over one in the same folder, and that one over the rest. Where several are left, VS Code lists them.
- **A Rust module** leads to its file, from `mod word;` as well as from a `use`.
- **It searches the Git repository the file is in**, whichever folder is open, or the open folder if there is none. It takes files with the same extension, and for JSP also Java and JavaScript.

### What It Does Not Do

- It knows the type of a variable only from its declaration, and nothing of what a call returns. `a.b().close()` goes by the name alone, so VS Code may list every `close` there is.
- It does not look into libraries. Their names lead nowhere, or to something in the repository that has the same name.
- It does not find references.
- It leaves JavaScript and TypeScript to VS Code, which has their language server built in.
- In a language ctags does not know, such as Blood, it finds only variables.

`ctagapult/` is the extension: one file of plain JavaScript, with nothing to build or download. Its `README.md` is what VS Code shows on the extension's Details page. This opens a window that has it straight from the folder:

```sh
code --extensionDevelopmentPath="$PWD/src/vscode/ctagapult" .
```

Then run `cargo local-install` and `lum vscode install ctagapult`. `package.json` carries its real version (`1.0.0`); lum appends `+sha<hash>` from the bundled files, so any change is another version. Bump `package.json` when the extension's own version changes.

## Blood

`blood/` is a copy of `editors/textmate` from [anomalyco/blood](https://github.com/anomalyco/blood) at v0.0.26: a manifest, a TextMate grammar, bracket and comment rules, its MIT license and its icon. It has no code and nothing to build. lum bundles it so the extension is installed, updated and removed with `lum vscode` instead of being fetched from GitHub on every install. Its `package.json` keeps upstream's version `0.1.0`; lum appends `+blood.0.0.26.sha<hash>` from the bundled files. Update `BLOOD_RELEASE` in `src/vscode/mod.rs` and `package.json` when vendoring a newer upstream copy.

## Tests

`tests/vscode_cli.rs` has a stand-in for `code` and covers what lum gives to it for both extensions. Nothing covers what Ctagapult finds: try a change of that in a window.
