# VS Code Extensions

`lum vscode` gives VS Code the extensions lum bundles:

| Name | Extension id | What it is |
| --- | --- | --- |
| `blood` | `anomalyco.blood` | Syntax highlighting and bracket rules for Blood, from upstream's TextMate extension (MIT) |
| `ctagapult` | `kitevi.ctagapult` | Ctrl+click to definitions, implementations and uses without a language server, using ripgrep and Universal Ctags |

The commands are those of [`lum vscode`](../items/README.md). `install` without a name installs both extensions; `update` without a name updates those lum installed. `install` installs an extension where it is missing or not the one this lum has, so a second run changes nothing. VS Code's `code` has to be on `PATH`; without it, the extensions are `unavailable`.

VS Code is the record:

- `ctagapult`: `1.0.0+sha<8 hex>`, hashed from its bundled files.
- `blood`: `0.0.0+blood.sha<8 hex>`, hashed from its grammar, language configuration, normalized manifest and icon. The `0.0.0` is only the SemVer core build metadata needs; it carries no version meaning.

Build metadata is preserved by `code --list-extensions --show-versions`; SemVer ignores it for precedence, but lum compares the full string and installs with `--force`, so VS Code replaces the old copy.

Open windows take a new extension up at once, but keep the old version of an updated one until they are reloaded.

## Ctagapult

`ctagapult` is a small extension of lum's own that has Ctrl+click go to definitions, and from a definition on to its implementations or uses. It needs no language server and keeps no index. It gets no new rules for the sake of one language; that and why it works this way are in [`CONTEXT.md`](../../CONTEXT.md).

### What It Needs

`rg` ([ripgrep](https://github.com/BurntSushi/ripgrep)) and `ctags` ([Universal Ctags](https://ctags.io)) on `PATH`. `lum mise install` installs `rg` everywhere and Universal Ctags on Linux and macOS; on Windows install Universal Ctags yourself. When a Ctrl+click needs one that is missing, VS Code shows a message that names it.

- Universal Ctags is `ctags`; in Homebrew it is `universal-ctags`. macOS has a `ctags` of its own, which is another program and counts as missing.
- `lum homebrew` holds only macOS casks; it no longer installs or removes command-line tools.

### What It Does

Ctrl+click, `F12`, Peek Definition and `gd` of the Vim extension all ask it.

- **A variable or a parameter** leads to the nearest declaration above it that is still in scope. Regular expressions find it in the file itself, so this works without `rg` and `ctags`.
- **Anything else**, such as a function, a type, a field or a constant: ripgrep finds the files with the word in them, and ctags parses only those.
- **Of several definitions with that name**, what stands around the word decides. For `a.close()` that is the type `a` is declared with, and that it is a call. After that, a definition in the same file wins over one in the same folder, and that one over the rest. Where several are left, those in a file or folder that this file names, such as in an import, win. VS Code lists what still remains.
- **A definition itself** leads on to what implements or extends it, such as the `impl`s of a Rust trait, and a method of it to the same method there. Where there is nothing of the kind, it leads to its uses: straight to the only one, or to a list of them.
- **A Rust module** leads to its file, from `mod word;` as well as from a `use`.
- **Ctrl+hover** shows the comment above a definition and its first lines.
- **The old side of a diff** in VS Code's Source Control works too, and leads to the definition as it is now.
- **It searches the Git repository the file is in**, whichever folder is open, or the open folder if there is none. It takes the files that ripgrep counts as the same language, such as `.c` and `.h`.

### What It Does Not Do

- It knows the type of a variable only from its declaration, and nothing of what a call returns. `a.b().close()` goes by the name alone, so VS Code may list every `close` there is.
- It does not look into libraries. Their names lead nowhere, or to something in the repository that has the same name. A member of a type that the repository does not define leads nowhere.
- Uses go by the name alone, so comments and other things with that name are among them. Only those of a variable are exact, and they are looked for in its own file.
- Ctrl+click on a definition that has implementations does not show its uses. `Shift+F12` does, or Go to References in the right-click menu.
- It leaves JavaScript and TypeScript to VS Code, which has their language server built in.
- In a language ctags does not know, such as Blood or JSP, it finds at most variables, and with `Shift+F12` the uses of any name.

`ctagapult/` is the extension: one file of plain JavaScript, with nothing to build or download. Its `README.md` is what VS Code shows on the extension's Details page. This opens a window that has it straight from the folder:

```sh
code --extensionDevelopmentPath="$PWD/src/vscode/ctagapult" .
```

Then run `cargo local-install` and `lum vscode install ctagapult`. `package.json` carries its real version (`1.0.0`); lum appends `+sha<hash>` from the bundled files, so any change is another version. Bump `package.json` when the extension's own version changes.

## Blood

`blood` packages upstream's standalone TextMate VS Code extension from `editors/textmate/` of [anomalyco/blood](https://github.com/anomalyco/blood) (MIT): manifest, TextMate grammar, bracket/comment rules, README and license, with lum's bundled `icon.svg` overlaid (upstream's `editors/textmate` has no icon). It has no code and nothing to build; no other editor grammar (`tree-sitter`, `zed`, `nvim`, `sublime`) and no `blood lsp` client is part of it.

One target, cached for 6 hours. The state file is `vscode-blood.json` in lum's platform state folder (`paths::state_dir`):

- **Fresh cache (under 6 hours since `checked_at`, or inside a retry backoff)**: used as is, with no network. `list`, `status`, `install` and `update` all use this one cached target, so `outdated` means an install changes the version and running `update` converges to `installed`.
- **Stale cache or no cache**: asks GitHub's `releases/latest` for the newest Blood release tag, downloads that tag's archive (`archive/refs/tags/<tag>.tar.gz`, outside the API rate limit), takes regular files of `editors/textmate/` and hashes the functional files. A new Blood release whose grammar/manifest did not change hashes to the same version and does not trigger a reinstall. A failed refresh keeps the old target (or the bundled fallback), leaves `checked_at` alone and sets a 15-minute `retry_after` so being offline does not stall every command. Short timeouts (5s connect, 15s read stall) bound a refresh.
- **Fallback**: until an upstream fetch has succeeded, lum falls back to the bundled v0.0.26 copy in `blood/` (`checked_at: 0`). After a failed refresh, `status` notes where the grammar came from.

Only when `blood` is installed in VS Code can `state` (`list`) trigger that once-per-6-hour refresh; otherwise `list` does not touch it. Installs go to `code --install-extension <vsix> --force` with `package.json`'s `version` rewritten to `0.0.0+blood.sha<8 hex>`.

`blood/` is the bundled v0.0.26 fallback copy of upstream's `editors/textmate` (plus lum's icon and README note). Refresh its files by copying them from a newer upstream tag if the bundled seed itself should move.

## Tests

`tests/vscode_cli.rs` has a stand-in for `code` and covers what lum gives to it for both extensions. It points `LUM_VSCODE_TEST_BLOOD_RELEASE` (release JSON) and `LUM_VSCODE_TEST_BLOOD_ARCHIVE` (tag tarball) at local fixture files and `XDG_STATE_HOME` at a temporary folder; unit tests in `src/vscode/blood.rs` cover unpacking and hashing directly. Nothing covers what Ctagapult finds: try a change of that in a window.
