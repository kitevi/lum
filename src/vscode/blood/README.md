# Blood for VS Code

Syntax highlighting (`source.blood`) and bracket/comment editing rules for the Blood programming language, backed by TextMate (`blood.tmLanguage.json`).

This extension comes with [lum](https://github.com/kitevi/lum) and is installed by `lum vscode install blood`. It is a copy of `editors/textmate` from [anomalyco/blood](https://github.com/anomalyco/blood) at v0.0.26, under the MIT license; see [LICENSE](./LICENSE).

## Features

- TextMate syntax highlighting for `.blood` files.
- Auto-closing brackets and quotes, `//` line-comment toggling, and brace indentation rules.
- Breakpoints in `.blood` files for a debugger extension.
- No language server: the extension starts no `blood lsp`, so it shows no errors, hover text or definitions.

## Source

The grammar, language configuration and license come from [anomalyco/blood](https://github.com/anomalyco/blood) at v0.0.26, with lum's icon. lum bundles this folder as the offline fallback; installed extensions normally track upstream's newest release, versioned `0.0.0+blood.sha<hash>`.
