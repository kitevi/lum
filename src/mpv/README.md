# mpv Subcommand

`lum mpv` sets up mpv's config folder: uosc and thumbfast from their upstream repositories, and a few settings in mpv's own files. It does not install mpv itself; that is the package manager's job, and lum says so when `mpv` is not on `PATH`. Linux and macOS only.

## CLI Shape

```sh
lum mpv install [--force] [--dry-run]
lum mpv update [--force] [--dry-run]
lum mpv status
lum mpv uninstall
lum mpv config-path
```

- `install` installs each script that is not installed, then puts lum's settings in place. Run again, it changes nothing, and needs no network when nothing is missing. Files that went missing come back.
- `update` moves each installed script to the newest commit of its repository, and its helper to the newest release, then puts the settings back. It fails when lum has installed nothing yet, and says which scripts are not installed or not lum's.
- `--dry-run` fetches what a run would, checks what stands in the way and prints what would change, but writes nothing in the config folder. It fails for the reasons the run would.
- `--force` replaces files that lum did not install and that differ from upstream. Without it they fail the command.
- `status` prints the config folder, each script's state, installed and newest commit, its helper, and the owned settings that drifted. It exits 0 whatever it finds; the newest commit reads `unknown (…)` when GitHub cannot be reached.
- `uninstall` removes the files lum installed, and the folders that leaves empty. Settings and every other file stay.
- `config-path` prints the config folder.

## Config Folder

`$MPV_HOME`, else `mpv` in `$XDG_CONFIG_HOME` or `~/.config`. That is where mpv looks, and on macOS too, not `~/Library`.

## Scripts

`SCRIPTS` in `catalog.rs` lists what lum installs. A `Script` names its GitHub repository and maps files of it to paths in the config folder: a path ending in `/` takes a folder with everything in it, any other takes one file. Adding a script is adding one entry; a script nobody needs lum for can simply be copied into `scripts/`, since lum leaves files it did not install alone.

| Script | Repository | Installed as |
| --- | --- | --- |
| `uosc` | `tomasklaen/uosc` | `src/uosc/` as `scripts/uosc/`, and its two fonts in `fonts/` |
| `thumbfast` | `po5/thumbfast` | `thumbfast.lua` as `scripts/thumbfast.lua` |

Scripts follow the newest commit of the repository's default branch, not its releases (ADR-0039). lum resolves that commit through the GitHub API (`/commits/HEAD`), downloads GitHub's archive of exactly that commit, and unpacks only the files the script maps. Links and paths that are not plain names are ignored, and an archive that lacks something the script maps fails with its name, which is how a file moved upstream shows up. Nothing is written to the config folder before everything was fetched: the files are staged in a hidden folder inside it, then renamed into place one by one.

### Helper

uosc calls a command line helper, ziggy, for subtitle search, downloads and the clipboard. uosc runs without it. Upstream builds it for releases only, so lum takes it from the newest release's `uosc.zip`, on its own schedule: the commit and the helper's release are tracked apart. The Linux helper is for x86-64 only, and lum installs none on other CPUs. The macOS helper is for Intel and runs on Apple silicon under Rosetta.

## What lum Owns

`mpv-state.json` in lum's config folder lists, per script, the commit and every file lum put in the config folder, and the helper's release and file. An update replaces exactly those files, deletes the ones upstream dropped (and folders that leaves empty), and touches nothing else. A file lum did not install blocks the install unless it is byte for byte what lum would write, so lum takes over an existing setup without `--force` only when the files are the same. An edit to a file lum installed is lost on the next update that changes it.

lum keeps one config folder, the one it installed into last. In another (a different `$MPV_HOME`) it has installed nothing, so `update` and `uninstall` fail there instead of deleting by path, and an `install` there replaces the record.

A script's state is `installed`, `missing` (lum installed it and files are gone), `unmanaged` (its files are there, but lum did not install them) or `not installed`.

## Settings

lum owns these keys and leaves every other line alone (ADR-0026, ADR-0027). The files are created when they do not exist.

| File | Keys |
| --- | --- |
| `mpv.conf` | `border=no` and `osd-bar=no`, since uosc draws its own title bar and controls; `hwdec` (`vaapi` on Linux, `videotoolbox` on macOS); `keepaspect-window=no`, so the window manager decides the size and mpv letterboxes in it; `video-sync=display-resample`, which keeps uosc smooth |
| `input.conf` | uosc's bindings: `MBTN_RIGHT` and `menu` open its menu, `>` and `<` go to the next and previous file, `o` opens a file, `p` the playlist, `s` and `a` the subtitle and audio menus, `tab` the progress bar |
| `script-opts/uosc.conf` | `autoload=yes`: open the next file of the folder when one ends |

The settings editor of `lum apps` (`src/apps/settings.rs`) reads these files through two dialects, described in `src/apps/README.md`. Options before the first `[profile]` of `mpv.conf` are in a section named `""`. A missing option is added after the last of them, never inside a profile, and an option that is in a profile and not before it counts as missing.

## Storage

- state: `config_dir()/mpv-state.json`, in lum's config folder like `apps-state.json`.
- staging: `.lum-mpv-*` inside the mpv config folder (the system's temporary folder for `--dry-run`), removed when the command ends.

## Tests

Integration tests in `tests/mpv_cli.rs` run without network access. `LUM_MPV_TEST_ARCHIVE_<NAME>` points at a `.tar.gz` in place of a script's repository, with its checksum standing in for the commit, so a changed file is a new commit; `LUM_MPV_TEST_HELPER_<NAME>` points at a zip in place of the release asset, and its checksum is the version. `MPV_HOME` and the XDG variables keep everything in a temporary folder. The tests set the sources to files that do not exist, so a command that fetches when it should not fails. Unpacking, the archive path rules and both settings dialects have unit tests.
