# Blood for VS Code

Syntax highlighting (`source.blood`) and bracket/comment editing rules for the Blood programming language, backed by TextMate (`blood.tmLanguage.json`).

This extension comes with [lum](https://github.com/kitevi/lum) and is installed by `lum vscode install blood`. It is a copy of `editors/textmate` from [anomalyco/blood](https://github.com/anomalyco/blood) at v0.0.26, under the MIT license; see [LICENSE](./LICENSE).

## Features

- TextMate syntax highlighting for `.blood` files.
- Auto-closing brackets and quotes, `//` line-comment toggling, and brace indentation rules.
- Breakpoints in `.blood` files for a debugger extension.
- No language server: the extension starts no `blood lsp`, so it shows no errors, hover text or definitions.

## Source

The grammar, language configuration, license and icon come from [anomalyco/blood](https://github.com/anomalyco/blood) at v0.0.26. lum bundles them so the extension is installed and updated with lum. Its installed version is upstream's `0.1.0` plus `blood.0.0.26` and a hash of these files as SemVer build metadata.
