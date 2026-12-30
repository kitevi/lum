# Agent Instructions

## Dependency Selection

1. **Check [blessed.rs](https://blessed.rs) first.** If a crate is listed for the category you need, prefer it. This is a soft rule — deviations are fine with a brief justification.
2. **Fallback: well-known Rust crates.** If blessed.rs doesn't cover the need, pick widely-adopted, well-maintained crates (e.g. `serde`, `tokio`). Avoid niche or unmaintained options.
3. **Cross-platform required.** Every dependency must compile and run on Linux, macOS, and Windows. Do not introduce crates that break on any of the big three.
4. **Prefer dependencies over own code.** Always take a well-maintained dependency instead of writing it yourself. The goal is as few lines to maintain in lum as possible.

`usage-rs` is a deliberate exception to blessed.rs's clap recommendation: it generates the usage spec and dynamic completions. Keep typed CLI declarations in `src/cli.rs` and dispatch as an explicit match in `src/main.rs`.

## Platform Support

- **Gate execution, not visibility.** Commands, setup and configuration items, and list entries are visible on every platform. Check platform support when running (or in `state`/`plan`, returning `unavailable`) and fail with a clear message; do not hide them with `#[cfg(...)]`, catalog filters or list filters.

## CLI Conventions

- **A group holds commands only.** Run bare, it prints help and exits 2; it never reads its first word as a name or a number.
- **One spelling per command.** Use whole words and no aliases. A rename replaces the old name; unknown subcommands and flags are errors.
- **Shared names mean the same thing.** `list` shows a catalog; `status` shows state without changing it; `install`, `update` and `uninstall` manage what lum installs or sets up; `sync` converges a user config file; `on` and `off` switch something lum can switch back. `--dry-run` belongs on `install`, `update` and `uninstall`.
- **Catalog names complete** through usage-rs completers. Numbers, URLs, backup codes and secrets complete nothing rather than file names.
- **Output reads the same in every group.** `status` prints `Key: value` lines. Use the shared state words from `src/items` (`installed`, `outdated`, `unmanaged`, `not installed`, `unavailable`; fetch failures may report `unknown`). Hints quote the command to run in backticks, and no message starts with a `[lum …]` tag.
- **Every command declares its effect** in the usage spec: `read`, `write` or `destructive`. A test fails when a command has none.
- **Exit codes say whether the command worked, not what it found.** 2 for parser/usage errors (unknown command or flag, missing argument, wrong type or range); 1 for runtime failures, including an unknown name whose message lists the known names; 0 when the command ran, even if `status` reports something wrong.
- **Keep user output plain and script-friendly.** Diagnostic detail goes to the always-on rotating `tracing` log (daily, 7 days, platform state-dir `logs`, `info` default, `RUST_LOG` raises). Use `anyhow` internally. Never log secrets; the hidden Git credential helper must bypass tracing.

## Local Documentation

Before changing a subsystem, read its local README:

- `src/backup/README.md` for the `lum backup` subcommand.
- `src/display/README.md` for the `lum display` subcommand.
- `src/env/README.md` for the `lum env` subcommand.
- `src/git_id/README.md` for the `lum git-id` subcommand.
- `src/items/README.md` for the `lum vscode`, `lum configuration` and `lum setup` subcommands, and then the README it names for what you change.
- `src/mise/README.md` for the `lum mise` subcommand.
- `src/homebrew/README.md` for the `lum homebrew` subcommand.
- `src/k1/README.md` for the `disable-k1` setup item.
- `src/radio/README.md` for the `lum radio` subcommand.
- `src/vol/README.md` for the `lum vol` subcommand.
- `src/yt/README.md` for the `lum yt` subcommand.
- `src/tray/README.md` for the tray icon `lum radio` and `lum display` share.
- `xtask/README.md` for repository maintenance tasks and local installation.

Keep `AGENTS.md` policy-level. Put subsystem implementation details in the subsystem README and durable trade-off decisions and project-wide rationale in `CONTEXT.md`.

## Local Install Workflow

Use `cargo local-install` as the canonical local install command for lum. Do not customize or replace Cargo's built-in `cargo install`; treat it only as a standard Rust fallback.
