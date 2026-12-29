# Tools Subcommand

`lum tools` manages a hardcoded catalog of developer tools installed into the same directory printed by `lum env bin-dir`.

## CLI Shape

```sh
lum tools install <tool> [--force]
lum tools list
lum tools status <tool>
lum tools sync [--dry-run]
lum tools uninstall <tool>
lum tools update <tool> [--force]
```

There is no opt-in catalog behavior and no `--all` flag. `sync` is the all-tools operation: it inspects every hardcoded tool, installs missing tools, updates outdated tools, and skips up-to-date tools. A binary lum does not manage stays as it is, and `sync` says so. `update` targets one named tool only. `status` shows the installed version next to the latest release, which it looks up on GitHub. `uninstall` removes a tool lum installed and forgets it; it refuses a binary lum does not manage. A tool's [VS Code extension](#vs-code-extensions) goes along with each of these.

## Storage

Use lum's centralized platform directory policy (`directories::ProjectDirs::from("dev", "ppowo", "lum")`):

- state: `config_dir()/tools-state.json`
- entrypoints/install path: `data_dir()/bin`, matching `lum env bin-dir`
- folders of tools kept whole: `data_dir()/tools/<tool>`

No vex state is read or migrated. If moving from vex, reinstall or sync tools manually with `lum tools`.

## Catalog

| Tool | Linux | macOS | Windows |
| --- | --- | --- | --- |
| `blood` | `blood-<version>-linux-{x86_64,arm64}.tar.gz` | `blood-<version>-macos-arm64.tar.gz` (Apple Silicon) | — |

Entries are in `CATALOG` in `catalog.rs`. Besides its name and repository, a tool has:

- `builds`: the release asset for each OS and CPU. A tool shows up only where it has one: elsewhere `list`, `sync` and completion leave it out, and lum does not know its name. A build's `note` is printed after an install, for what lum cannot do itself.
- `keep_folder`: whether the tool needs the files beside its binary. If so, lum keeps the whole archive in `data_dir()/tools/<tool>` and links the binary into the bin directory. If not, it takes only the binary.
- `version_args`: how to ask the tool for its version. With none, lum goes by the version it installed.
- `vscode_extension`: the folder in the tool's repository that holds its VS Code extension, the extension's id, and an icon for it.

Do not resurrect stale README-only tools from vex.

## Blood

[Blood](https://github.com/anomalyco/blood)'s archive has no top-level folder. It holds the compiler, `blood`; the standard library it looks for beside its own executable, `std-store/`; and an agent skill for that version, `share/skill/`. `blood-dev`, for work on the compiler itself, is not linked into the bin directory.

- lum does not run `blood --version`. In a project that pins a compiler version, that runs the pinned version instead, and downloads it when it is missing.
- `blood update` refuses a compiler outside `~/.blood`, so only lum replaces its copy. The versions projects pin go to `~/.blood`, which lum never touches.
- The prebuilt compiler still runs the system's Clang to compile a program. On Linux the debug builds that `blood run` and `blood test` make need lld as well ([anomalyco/blood#59](https://github.com/anomalyco/blood/issues/59)). `blood build` and `--release` link with GNU ld. When that is fixed, shorten `BLOOD_LINUX_NOTE` and the note in the main README.

See [ADR 0046](../../docs/adr/0046-tools-keeps-bloods-folder-whole.md).

## VS Code Extensions

A tool can have a VS Code extension in its repository that is not on the Marketplace, as Blood has in `editors/textmate`. lum installs it along with the tool where VS Code's `code` is on `PATH`, and says that it skipped it elsewhere.

- **Version**: the tool's. lum takes the folder at the tag of the tool's release and writes the release's version into its `package.json`. VS Code then says itself which release it has (`code --list-extensions --show-versions`), so `tools-state.json` holds nothing about it.
- **What changes**: a missing extension is installed and an older one updated, also when the tool itself is up to date. A newer one did not come from lum. It stays, through an `uninstall` too, unless `install` or `update` gets `--force`. Blood's own number is 0.1.0, so a copy installed by hand counts as newer until Blood gets there.
- **Download**: only the folder, file by file, through GitHub's contents API. Blood's is 14 KB; the archive of its repository is 43 MB.
- **Icon**: Blood's extension has none, so lum adds Blood's logo, `blood.svg`. An icon that upstream adds itself takes its place.
- **Package**: a zip with the files in `extension/`, which is all that `code --install-extension` needs. lum passes it `--force`: without it, `code` keeps a newer version and still exits with 0. [`lum vscode`](../vscode/README.md) installs lum's own extension the same way.
- **No build**: a manifest with `main` or `browser` means code that has to be built first, so lum refuses it. It also refuses one whose id is not the catalog's.
- **Failures** are warnings. The tool is in place by then, VS Code keeps what it had, and the next `sync` tries again.

Open windows take a new extension up at once, but keep the old version of an updated one until they are reloaded. VS Code pins what it installs from a file, so it would not replace lum's copy with one of the same id from the Marketplace.

See [ADR 0047](../../docs/adr/0047-tools-installs-bloods-vs-code-extension.md).

## Safety

`install` errors when a tool is already managed/installed unless `--force` is passed.

Existing unmanaged files in the install path are protected by default. `--force` may overwrite/take over an unmanaged file and record ownership in `tools-state.json`.

A download must match the SHA-256 GitHub lists for the asset. Where GitHub lists none, downloading the same release asset again must match the recorded one. A VS Code extension has no such checksum: it comes over HTTPS from the tool's own repository, at the tag of the release.

A folder is unpacked beside the previous one and renamed into place, with the swap `lum apps` uses. If an update fails before that, the previous version keeps working.

## Implementation

Use a clean Rust implementation. Keep the behavior and resolver logic from vex where useful, but do not port the Go structure directly. Avoid shelling out to `curl`, `tar`, or `unzip`; downloads, archive extraction, checksums, and installation should be pure Rust and cross-platform.

Integration tests live in `tests/tools_cli.rs` and run on Linux and macOS without network access: `LUM_TOOLS_TEST_ARTIFACT_<NAME>` points at a local archive, which lum takes for version 0.0.1, `LUM_TOOLS_TEST_EXTENSION_<NAME>` at a local folder with the VS Code extension, and the XDG variables keep everything in a temporary folder. `PATH` is a folder of the test's own, with a stand-in for `code` or nothing, so a test never changes the VS Code of the machine it runs on.

## Version Ordering

Versions use SemVer precedence: prereleases precede stable releases, and build metadata does not affect ordering. A leading `v` is accepted, and omitted minor or patch components default to zero.

Identical version strings are unchanged. Differing versions that cannot be parsed report an error instead of silently treating invalid components as zero. `tools update --force` bypasses version ordering.

See [ADR 0016](../../docs/adr/0016-tool-version-ordering.md) for the format and error-handling decisions.
