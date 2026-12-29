# lum tools Installs Blood's VS Code Extension

## Status

Accepted. Builds on ADR-0046.

## Context

Blood's repository holds a VS Code extension for syntax highlighting, `editors/textmate`: a manifest, a TextMate grammar and bracket rules, and no code. Upstream publishes it neither on the Marketplace, where the Blood extensions are other people's, nor on Open VSX, nor with its releases. Its README tells you to package and install it by hand, and nothing updates it after that.

Its version does not help. The manifest says 0.1.0 while the compiler is at 0.0.19, and no step of upstream's releases changes it. VS Code goes by that number: asked for an older version than the one it has, `code --install-extension` keeps the newer one and still exits with 0.

What the extension belongs to is a version of the compiler. Upstream tests the grammar against the compiler's keywords, retired ones included, and Blood, in pre-alpha, drops syntax without a transition.

## Decision

- **The extension comes with the tool.** `lum tools install`, `update` and `sync` bring it to the tool's release, `status` shows it and `uninstall` removes it. It has no command, catalog entry or state of its own.
- **It has the tool's version.** lum takes the folder at the tag of the compiler's release and writes the release's version into the manifest, as `vsce package <version>` does. VS Code shows that version, and every release is newer than the last.
- **VS Code is the record.** lum asks `code` which version it has. An extension removed in VS Code comes back with the next `sync`, like a tool whose binary is gone.
- **A newer version stays.** lum never installs one newer than the tool, so it came from elsewhere. `--force` replaces it.
- **PATH is the opt-in.** Without `code`, lum says that it skipped the extension and goes on.
- **Only the folder is downloaded**, through GitHub's contents API. `lum dotfiles` takes the archive of a whole repository (ADR-0049); Blood's is 43 MB, for 14 KB of extension.
- **lum builds nothing.** It refuses an extension that runs code, by the `main` or `browser` of its manifest.
- **lum adds an icon**, Blood's logo, since upstream's manifest names none. One that upstream adds later wins.
- **A failure is a warning**, as with the launcher of an app: the tool itself is in place.

## Consequences

- Another tool with an extension like this needs one more field in its catalog entry.
- A copy installed by hand is 0.1.0 and counts as newer until Blood gets there. `lum tools update blood --force` takes it over, and downloads the compiler again to do so.
- An open VS Code window keeps the old grammar after an update until it is reloaded, and does not say so. lum does.
- Upstream's README announces support for its language server. That extension will run code, so lum will keep the last one without it, and warn on every `sync`, until this is decided again.
- Once upstream publishes the extension, the catalog field can go. VS Code pins an extension it got from a file, so the published one takes over only when lum's copy is uninstalled, or **Auto Update** is turned on for it.
- Only VS Code gets it. Cursor, Windsurf and VSCodium take the same package, but lum does not look for them.
