# lum tools Keeps Blood's Folder Whole

## Status

Accepted.

## Context

[Blood](https://github.com/anomalyco/blood) is a programming language in early pre-alpha. Each release has prebuilt archives for Linux, on x86-64 and arm64, and for Macs with Apple Silicon. An archive holds more than the compiler: `blood` looks for its standard library, `std-store/`, beside its own executable, and an agent skill for that version is in `share/skill/`.

`lum tools` could only take one binary out of an archive, and its catalog was empty. `lum apps` keeps whole folders, but it is for desktop programs: it writes a launcher and refuses to touch an app while it runs.

Blood also has an installer and an updater of its own. They keep compiler versions in `~/.blood`, and a project can pin one, which Blood then runs, and downloads if it has to.

## Decision

- **Blood is a tool, not an app.** It is a command that has to be on `PATH`, with nothing to launch from a desktop.
- **lum installs the prebuilt release.** It compiles nothing and does not run Blood's installer.
- **A tool can keep its folder.** lum unpacks the archive into `data_dir()/tools/<tool>` and links the binary into the bin directory. Blood resolves the link before it looks for its standard library. The folder is swapped in the way `lum apps` does it.
- **The folder's name has no version.** A path into it, such as the skill's, survives an update. lum keeps one version, and leaves pinned ones to Blood.
- **lum goes by the version it installed.** `blood --version` answers for the version the current project pins, and may download it first.
- **A tool shows up only where upstream builds it**, by OS and by CPU. An app is also listed, as unavailable, on a machine whose CPU has no build; tools have no such state.
- **A download must match the SHA-256 GitHub lists for the asset.** Until now lum could only notice that an asset had changed since the last install.

## Consequences

- Another tool that needs its folder is a catalog entry. The link is a symlink, which Windows allows only to administrators or in Developer Mode, so a Windows build needs an answer to that first.
- `lum tools sync` installs Blood, a 125 MB download, on every machine Blood supports.
- An update deletes the previous folder, so a `blood` that is still running, such as its language server, can fail until it is restarted.
- The compiler needs Clang from the system to compile a program, and on Linux lld too for as long as [anomalyco/blood#59](https://github.com/anomalyco/blood/issues/59) is open. lum prints that after installing and does not check for either.
