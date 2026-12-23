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

There is no opt-in catalog behavior and no `--all` flag. `sync` is the all-tools operation: it inspects every hardcoded tool, installs missing tools, updates outdated tools, and skips up-to-date tools. A binary lum does not manage stays as it is, and `sync` says so. `update` targets one named tool only. `status` shows the installed version next to the latest release, which it looks up on GitHub. `uninstall` removes a tool lum installed and forgets it; it refuses a binary lum does not manage.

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

Do not resurrect stale README-only tools from vex.

## Blood

[Blood](https://github.com/anomalyco/blood)'s archive has no top-level folder. It holds the compiler, `blood`; the standard library it looks for beside its own executable, `std-store/`; and an agent skill for that version, `share/skill/`. `blood-dev`, for work on the compiler itself, is not linked into the bin directory.

- lum does not run `blood --version`. In a project that pins a compiler version, that runs the pinned version instead, and downloads it when it is missing.
- `blood update` refuses a compiler outside `~/.blood`, so only lum replaces its copy. The versions projects pin go to `~/.blood`, which lum never touches.
- The prebuilt compiler still runs the system's Clang to compile a program. On Linux the debug builds that `blood run` and `blood test` make need lld as well ([anomalyco/blood#59](https://github.com/anomalyco/blood/issues/59)). `blood build` and `--release` link with GNU ld. When that is fixed, shorten `BLOOD_LINUX_NOTE` and the note in the main README.

See [ADR 0046](../../docs/adr/0046-tools-keeps-bloods-folder-whole.md).

## Safety

`install` errors when a tool is already managed/installed unless `--force` is passed.

Existing unmanaged files in the install path are protected by default. `--force` may overwrite/take over an unmanaged file and record ownership in `tools-state.json`.

A download must match the SHA-256 GitHub lists for the asset. Where GitHub lists none, downloading the same release asset again must match the recorded one.

A folder is unpacked beside the previous one and renamed into place, with the swap `lum apps` uses. If an update fails before that, the previous version keeps working.

## Implementation

Use a clean Rust implementation. Keep the behavior and resolver logic from vex where useful, but do not port the Go structure directly. Avoid shelling out to `curl`, `tar`, or `unzip`; downloads, archive extraction, checksums, and installation should be pure Rust and cross-platform.

Integration tests live in `tests/tools_cli.rs` and run on Linux and macOS without network access: `LUM_TOOLS_TEST_ARTIFACT_<NAME>` points at a local archive, and the XDG variables keep everything in a temporary folder.

## Version Ordering

Versions use SemVer precedence: prereleases precede stable releases, and build metadata does not affect ordering. A leading `v` is accepted, and omitted minor or patch components default to zero.

Identical version strings are unchanged. Differing versions that cannot be parsed report an error instead of silently treating invalid components as zero. `tools update --force` bypasses version ordering.

See [ADR 0016](../../docs/adr/0016-tool-version-ordering.md) for the format and error-handling decisions.
