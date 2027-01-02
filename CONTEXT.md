# Lum

Lum is an opinionated CLI toolbox for automating personal developer workflows.

Subsystem language lives with each subcommand's local README when it grows beyond project-wide vocabulary. Durable decisions and constraints that cannot be read off the code live here.

## Language

**Radio playback**:
Internet radio playback owned by `lum radio`, implemented by controlling an external `ffplay` process and storing lightweight state. While a station is loaded, its hidden station runner (a subprocess of `lum` itself, not a daemon) also shows a system tray with a Stop/Play toggle, the station list and Quit, and the status tray's lines while it runs.
_Avoid_: Radio daemon, service, server, custom Radio player process

**Status tray**:
The tray icon `lum display off` starts on macOS to show which monitors have HiDPI off. It is a hidden `lum` subprocess that lives only while HiDPI is off, hides while a station's tray shows the same lines, and exits by itself once HiDPI is back on.
_Avoid_: Display tray, display daemon, display service, status daemon

**K1**:
The idle power saving of an Intel network port, between its MAC and its PHY, that `lum setup` switches with the `disable-k1` item. The driver's flag for it reads the other way round: `disable-k1` on is K1 off.
_Avoid_: EEE, which is a different power saving, between the port and the router

## Scope

- lum is a thin coordinator over other tools and managers, not an installer framework. `lum packages`/`src/apps`, `lum tools`, the custom font downloader, and `lum repos` were deliberately removed; old command names fail with exit 2 and have no aliases.
- On macOS, mGBA (`mgba-app`), Snes9x (`snes9x`) and Tern (`stencil-tern`) are Homebrew casks; on Linux and Windows they are user-installed. Blood's compiler comes from mise; its VS Code syntax extension (tracking upstream's TextMate extension) and Ctagapult (bundled in lum) come from `lum vscode`. DMCA Sans Serif comes from Fontist through mise (`lum font`).
- lum no longer reads or manages `apps-state.json`, old app launchers, `repos.json`, `repos-watch-state.json` or `~/Documents/CodeMirror`; leave any existing copies alone unless the user asks to delete them.

## Package managers

- `lum mise` and `lum homebrew` are top-level commands that own the manager itself and its global config/list. `install` bootstraps the manager when missing, writes lum's config folder anew (deleting extras), then converges; `update` upgrades only when needed; `uninstall` removes lum's config and its tools or packages (Homebrew itself and its taps stay, and it refuses a Brewfile that is not lum's).
- The lists flow from lum to the machine only. Never dump installed state back into `config.toml` or the Brewfile (`brew bundle dump` is not used); whatever is installed but not listed is removed.
- Everything mise can install in any form goes on mise's list, even if older or differently built. Sole exception: `mpv` stays off it because conda-forge's build has no Lua scripts, yt-dlp or windowing output (and disables Cocoa). Linux takes `mpv` from the package manager; macOS keeps it in Homebrew (`brew "mpv" if OS.mac?`). Homebrew's Brewfile otherwise holds macOS casks and taps; casks are gated with `if OS.mac?`.
- Command-line tools (`yt-dlp`, `ffmpeg`/`ffplay`, `mpv`, `ctags`, `rg`, `python3`) are still resolved from `PATH`; lum never downloads them itself. Missing tools fail before side effects; `lum mise install` installs most of them, while `mpv` comes from the package manager on Linux and Homebrew on macOS. Fontist is `gem:fontist` on mise with `ruby = "latest"`; `lum font` and Tern run `mise exec -- fontist install "DMCA Sans Serif" --location user --update-fontconfig` with `MISE_AUTO_INSTALL=false`. A Tern font failure is a note, not a Tern failure; the font remains on Tern uninstall.

## Managed items

- `lum vscode`, `lum configuration` and `lum setup` share one item model: `state` is local and offline; `plan(Intent, force)` is the single source of truth for `status`, `--dry-run`, `install` and `update`. `installed` means an install plan has no local changes; drift, extras or missing pieces are `outdated`. A newer upstream release is not local state: `list` stays offline while `status`/`--dry-run` may fetch or query managers.
- The groups are split by ownership, not kind: `vscode` bundles extensions; `configuration` is fully lum's (mpv, Tern; install deletes extras without `--force`); `setup` is partial (zsh block, K1, macOS settings). Names are unique across groups and a wrong-group name hints the right command. `configuration` and `vscode` install/update without names; `setup install` and `uninstall` require names; every bare `update` skips items that are not lum's or are unavailable. `lum setup` asks `Apply <name>? [y/N]` or `Uninstall <name>? [y/N]` for each item with changes unless `--yes`; without a terminal it fails before changing anything unless `--yes` is passed, and `--dry-run` never asks.
- There is no common state record for configs or package managers; compare files and manager state directly. VS Code itself is the record for extensions. Platform support is visible everywhere; unsupported items are `unavailable` and execution is gated (see `AGENTS.md`).

## Configuration ownership

- `lum configuration` items own the app's entire config folder: there is no user part. `install` replaces what differs and deletes extras, and `uninstall` removes all config; there is no state record. What the app keeps for itself (sessions, histories, SponsorBlock's ID, Tern's own state) is excluded by each app's catalog rules.
- lum's own config files live in `config/`; third-party scripts come from GitHub's archive of the default branch `HEAD` at the newest commit, taking only catalog-listed files. Nothing changes until everything is fetched, so an offline install leaves the folder untouched and `status` reports `unknown` on a fetch failure. Symlinks are deleted, not followed; the config folder itself may be a link. lum refuses a config folder that could hold more than the app's own, such as the home folder.
- Tern settings are compared semantically; missing keys are named without values because Tern can store agent tokens. lum writes while Tern runs and asks its windows to reload through `tern ctl` (`reload_config` + `style`), but never restarts Tern itself; it only names `tern restart`. Plugins go through `tern plugin install/list/remove`; stray files are removed directly, and uninstall falls back to direct deletion when Tern is missing. Tern's ownership mark is `Written by lum` in the theme (the old plugin mark is still recognized).
- mpv uses one config folder with an image mode instead of a second `mvi` folder; image-mode keys are nsxiv's and the mouse only drags the window. uosc is installed without its ziggy helper or autoload options; SponsorBlock uses po5's defaults and owns `g`. The 32-pixel Wayland resize band is Linux-only (macOS has no band and must not get those options).

## YouTube

- `lum yt` is a thin wrapper over `yt-dlp`; no custom downloading, scraping or API. `rss` classifies input with the `url` crate and makes one `yt-dlp -J --flat-playlist` fetch; it prints the feed URL only and never fetches feeds. Video defaults to 1440p (`bestvideo[height<=1440]+bestaudio/best[height<=1440]/best`) with `--height` as the cap; audio is `bestaudio`.
- `audio` and `video` accept files as URL lists; each URL gets its own yt-dlp run, in order, stopping at the first failure and naming the URL (yt-dlp's own batch error handling is inconsistent). There is no `--file` flag; no aria2c (use `--concurrent-fragments 8`), no default rate limit, embed post-processing or `--tmp`; output directories use `-P` rather than `chdir`.

## Radio and tray

- Radio delegates all playback to external `ffplay`; do not add a custom audio stack, player process or IPC. The hidden runner supervises ffplay, supports direct stream URLs only (no YouTube page resolution), and records state in `radio-player.json`. Legacy ffplay/playlist-runner state still parses and reports `stopped`.
- Recovery belongs to the external-player adapter: `-autoexit`, a 15-second `-rw_timeout`, reconnect flags, respawn backoff of 2/5/15/30 seconds, a 60-second session resetting the failure streak, and 5 consecutive short failures notifying, logging and exiting. Every station adds `-infbuf` and 5 seconds of leading silence (`adelay`) for realtime streams, and ffplay warnings go through the runner to `lum.log`.
- The tray is optional and hosted in-process: a station runner owns its tray; on macOS the hidden status tray (`__status_tray`) lives while HiDPI is off and exits once it is back on. There is no tray daemon or IPC; processes share state through files and a lock, polling every 2 seconds (status lines at most every 10). Linux must use `tray-icon`'s `ksni` D-Bus backend, never its GTK default, because GTK would make every lum command require GTK just to start. The icon is drawn in code on a 16-unit grid with accessible contrast; clicking the icon is not portable, so all actions are menu items.
- The CLI has no pause or resume; pause is only the tray toggle. Pausing is not a stream failure and does not count toward backoff.

## Git identities

- `git-identities.json` is the source of truth; artifact ownership is marker-only (`lum:git-id`), with no state file. Unmarked files at managed paths are conflicts and must not be overwritten or deleted automatically; renaming an identity removes the old artifacts and creates a new key. Sync backs up removed identity artifacts (one owner-only archive each) and prunes backups older than 30 days.
- Folder routing uses Git `includeIf` plus per-identity `core.sshCommand = ssh -i ... -o IdentitiesOnly=yes`; lum does not write `~/.ssh/config` (except removing the legacy lum Host section) because a global `IdentityFile` can cause key fall-through to the wrong account and one bad line can break SSH for the machine. Direct SSH commands are not folder-aware.
- HTTP Basic credentials are plaintext in the JSON config (prefer narrowly scoped tokens); no OS keyring or generated credential-store file. On Unix the config is mode `0600` and the helper refuses group/other-readable files. The hidden credential helper reads config per request, so password-only edits need no sync; it bypasses tracing so protocol input and passwords never enter logs. Plain HTTP requires explicit `allow_insecure_http`. HTTP identities still get SSH signing keys but no SSH auth routing. lum's section in `~/.gitconfig` must stay last.

## Display, K1 and backup

- `lum display` uses CoreGraphics modes and root override files, never a virtual display or daemon. Retina is detected by IOKit's default-mode flag; Retina monitors are left alone. `on` is permanent and `off` lasts until logout; the override file is kept. `srgb` only applies where no custom profile is picked, asks yes/no (default no; no terminal writes nothing), keeps picked profiles, and has no reset.
- The `lum setup` `disable-k1` item is Linux e1000e only: `install` sets the runtime `ethtool` `disable-k1 on` flag and a udev rule for every boot; `uninstall` undoes both; all ports get it; `status` shows the kernel's damaged and intact counters. It replaced the old `lum shaping` and has no tray because K1 should stay off.
- `lum backup restore` treats downloaded archives as untrusted: entries outside the target directory (including `..`) are rejected, extraction happens in a fresh staging directory inside home, only the verified target directory is renamed into place, and nothing else in home is written. Old zzk `.tar.xz` codes are intentionally unsupported; x0.at codes cannot be restored because that host no longer accepts connections.

## HTTP and TLS

- lum is synchronous; use blocking `ureq` through `crate::github` (no Tokio or reqwest). One agent: `lum/<version>` user agent, 30-second connect timeout, 60-second read-stall timeout, no total cap. Stream downloads via `into_reader()`; ureq's buffered helpers cap bodies at 10 MB.
- Keep ureq's `gzip` feature off: transparent decoding of a `.tar.gz` served with `Content-Encoding: gzip` breaks backup verification.
- TLS is rustls on AWS-LC (post-quantum key exchange). `.cargo/config.toml` sets `AWS_LC_SYS_PREBUILT_NASM=1` for x86-64 Windows; an installed NASM still wins. `ureq::unversioned::multipart` is exempt from semver: pin ureq's minor version and recheck backup upload on upgrade.

## VS Code extensions

- Extensions are installed as lum-built `.vsix` packages, not from the Marketplace: lum's Ctagapult (bundled files, version `1.0.0+sha...`) and Blood's TextMate grammar from `anomalyco/blood`'s `editors/textmate` (MIT; version `0.0.0+blood.sha<8 hex>` over functional grammar files only, so releases that do not change the grammar do not churn). VS Code is the record (`code --list-extensions --show-versions`); without `code` they are `unavailable`. Install uses `--force` because SemVer ignores build metadata.
- Blood's grammar target comes from upstream's latest release (`releases/latest` tag + tag archive outside the API rate limit), cached in `vscode-blood.json` in lum's platform state dir for 6 hours (15-minute backoff on failure, short timeouts, stale cache or bundled v0.0.26 copy as offline fallback). `state`, `status` and `plan` share that one cached target so `update` always converges `outdated` to `installed`; this is the deliberate exception to `list` being strictly network-free.
- Ctagapult deliberately keeps no language server or index: on a click it uses ripgrep to find candidate files and ctags on those, with regex declarations for variables and context heuristics for definitions. It searches the file's Git repository (not libraries) and reports missing `rg`/`ctags` on demand. `rg` and `ctags` come from `PATH`/mise (Universal Ctags from mise on Linux and macOS; Windows installs it manually).
- Ctagapult serves Ctrl+click: a click on a definition leads on to what implements or extends it, or else to its uses, which go by name alone except for a variable's. It has no outline, no workspace symbols and no "Go to Implementations" in the right-click menu, since VS Code shows that entry on every word of a file rather than only where it works.
- Do not add language-specific rules to Ctagapult, such as the syntax, the file extensions or a ctags definition of one language, even when that language would gain from it: each one makes every later change harder. A new feature has to work from what `rg` and `ctags` say about any language. The rules it has are older than this one: fix them where they are wrong, but do not extend them. A language that `rg` and `ctags` do not fully support, such as Blood or JSP, gets no rules at all.
- ast-grep was tried in place of `ctags` and the regexes, and dropped: it found more, but took as much code, was slower in large repositories, depended on the node names of every grammar and knows fewer languages than `ctags`.
