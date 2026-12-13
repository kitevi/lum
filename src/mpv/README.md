# mpv Subcommand

`lum mpv` sets up mpv's config folder: uosc and thumbfast for video, SponsorBlock and a stream cache for YouTube, and for images an image mode with nsxiv's keys and a gallery. The scripts come from their upstream repositories; the rest is settings in mpv's own files. It does not install mpv itself; that is the package manager's job, and lum says so when `mpv` is not on `PATH`, or ffmpeg, which the gallery needs, or `python3`, which SponsorBlock needs. Image mode needs mpv 0.40 or newer. Linux and macOS only.

## CLI Shape

```sh
lum mpv install [--force] [--dry-run]
lum mpv update [--force] [--dry-run]
lum mpv status
lum mpv uninstall
lum mpv config-path
```

- `install` installs each script that is not installed, then puts lum's settings in place. Run again, it changes nothing, and needs no network when nothing is missing. Files that went missing come back.
- `update` moves each installed script to the newest commit of its repository, then puts the settings back. It fails when lum has installed nothing yet, and says which scripts are not installed or not lum's.
- `--dry-run` fetches what a run would, checks what stands in the way and prints what would change, but writes nothing in the config folder. It fails for the reasons the run would.
- `--force` replaces files that lum did not install and that differ from upstream. Without it they fail the command.
- `status` prints the config folder, each script's state, installed and newest commit, and the owned settings that drifted. It exits 0 whatever it finds; the newest commit reads `unknown (…)` when GitHub cannot be reached.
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
| `gallery-view` | `occivink/mpv-gallery-view` | `scripts/playlist-view.lua` and `script-modules/gallery.lua` as they are, and `scripts/gallery-thumbgen.lua` four times, as `scripts/gallery-thumbgen-1.lua` to `-4.lua`: each copy makes thumbnails beside the others |
| `image-viewer` | `occivink/mpv-image-viewer` | `scripts/status-line.lua` only; mpv does the rest itself |
| `sponsorblock` | `po5/mpv_sponsorblock` | `sponsorblock.lua` and `sponsorblock_shared/` as they are, in `scripts/` |

A file can be mapped more than once, to several paths.

SponsorBlock keeps its own defaults (ADR-0043): it skips sponsor segments and marks intros, outros, self-promotion and the like as chapters. It binds `g` `G` to submit a segment and `h` `H` to vote on one, which image mode's section covers while an image shows; `script-opts/sponsorblock.conf` is the user's.

uosc comes without its helper, ziggy, which upstream builds for releases only (ADR-0041): searching subtitles from uosc's menu needs it, and uosc's clipboard falls back to it where mpv has no clipboard of its own.

Scripts follow the newest commit of the repository's default branch, not its releases (ADR-0039). lum resolves that commit through the GitHub API (`/commits/HEAD`), downloads GitHub's archive of exactly that commit, and unpacks only the files the script maps. Links and paths that are not plain names are ignored, and an archive that lacks something the script maps fails with its name, which is how a file moved upstream shows up. Nothing is written to the config folder before everything was fetched: the files are staged in a hidden folder inside it, then renamed into place one by one.

## Image Mode

mpv shows videos, songs and images from one config folder (ADR-0040). Four profiles in `mpv.conf` switch it into image mode when a file shows as an image, a still that is not a song's cover art or an animated GIF, WebP or PNG, and back out for a video or a song:

- `[image]` shows an image at its own size, fitted to the window when it is bigger (`video-unscaled=downscale-big`), recentered when it gets smaller than the window, in a window that keeps its size, with the next file read ahead. The status line is on, and uosc's timeline and playback controls are off. The screen may sleep.
- `[image-bindings]` and `[non-image]` turn the `image` section of `input.conf` on and off through `input-commands`. The section is turned on with `allow-vo-dragging`, without which mpv starts no window drag over it. `user-data/lum/image` remembers which mode mpv is in through the moment between two files, when there is no track for a profile to look at. `[non-image]` also takes the zoom off.
- `[image-animation]` loops an animation instead of moving on.

Opening a file puts the others of its kind in its folder in the playlist (`autocreate-playlist=same`, mpv's own, in place of the `autoload.lua` script), and the folders in it after them, which open when the playlist reaches them; a `.cbz` or `.zip` opens as its pages. An image stays until the next is asked for (`image-display-duration=inf`), and each file starts centered, upright and unflipped (`reset-on-next-file`). The zoom is not in that list: it stays as it was set, so an image opens as large as the one before it, for as long as mpv runs, and a video or a song after an image starts unzoomed. These three are global, so videos get them too: opening a video lists the folder's videos.

### Keys

The `image` section of `input.conf` has nsxiv's image mode keys. It is on only in image mode, so videos keep mpv's and uosc's keys. `q` quits and `f` toggles fullscreen as in nsxiv, with mpv's own bindings.

| Keys | Does |
| --- | --- |
| `n` `Space` / `p` `Backspace` | next / previous image |
| `]` / `[` | ten images forward / back |
| `g` `Home` / `G` `End` | first / last image |
| `Enter` | the gallery |
| `D` | drops the image from the playlist, not from the disk |
| `r` | reloads the image |
| `b` | the status line: name, position in the playlist, size |
| `h` `j` `k` `l`, arrows | pan a fifth of the window, through mpv's `positioning` script |
| `Ctrl` with `h` `j` `k` `l` or the arrows, `PgUp` `PgDn` | pan a whole window |
| `H` `J` `K` `L` / `z` | to an edge / back to the middle |
| `+` `-` | zoom in / out, kept for the images after it |
| `=` / `w` / `W` / `F` | own size / own size unless bigger than the window / fit the window / fill it, each taking the zoom off |
| `<` `>` `?` | rotate left, right, half a turn |
| `\|` `_` | flip horizontally, vertically |
| `{` `}` / `Ctrl+g` | gamma / reset it |
| `Ctrl+[` `Ctrl+]`, `(` `)` | brightness, contrast |
| `a` | sharp pixels instead of smooth scaling |
| `A` | a checkerboard behind transparency |
| `s` | slideshow, five seconds an image |
| `Ctrl+Space` `Ctrl+a` / `Ctrl+n` `Ctrl+p` | play an animation / step a frame forward, back |

`h` `j` `k` `l` and the `Ctrl` page keys press the arrows and `PgUp` `PgDn`, so they move the gallery too, which binds those.

The mouse only drags the window, as with video: its buttons and wheel do nothing in image mode, in the gallery too. Only uosc's window buttons still take a click.

nsxiv has these and image mode does not: counts (`3n`), `e` and `E` to fit the width or the height, `Ctrl-6` back to the last image, the `Ctrl-x` key handler, and marks outside the gallery, with `N` `P` between them.

### Gallery

`Enter` opens the playlist as a grid of thumbnails, mpv-gallery-view's `playlist-view`. Arrows or `h` `j` `k` `l` move, `g` and `G` go to the first and the last, `Enter` opens the selected image and `Esc` closes the grid. `m` marks an image and `D` drops it from the playlist. When mpv quits, it writes the marked files to `mpv_gallery_flagged` in the folder mpv was started in. Thumbnails are square, as nsxiv's, 128, 192 or 256 pixels as the window grows, and cannot be resized with `+` `-` as in nsxiv.

ffmpeg makes the thumbnails, four at a time, into `~/.cache/thumbnails/mpv-gallery`, which lum leaves alone; mpv makes those of pages in an archive. The first look at a big folder is slower than nsxiv's: about a second for a screen of manga pages.

## Resizing

lum turns the border off, so nothing outside the window takes a press. Under Wayland, mpv resizes from a band inside the window instead: a left press within 32 pixels of an edge resizes it, and any other press moves it (ADR-0044). The band is 16 pixels by default, and uosc's timeline and window buttons covered it where they reach an edge, so lum widens it and starts uosc's controls past it, behind a border that draws nothing. Fullscreen and maximized windows have neither, and mpv shows no resize cursor before the press. Under X11 the band does nothing while uosc's controls stay in from the edge. macOS has no band: its window resizes from the system's own thin edge, like any other, and lum writes neither setting there.

## What lum Owns

`mpv-state.json` in lum's config folder lists, per script, the commit and every file lum put in the config folder. An update replaces exactly those files, deletes the ones upstream dropped (and folders that leaves empty), and touches nothing else. A file lum did not install blocks the install unless it is byte for byte what lum would write, so lum takes over an existing setup without `--force` only when the files are the same. An edit to a file lum installed is lost on the next update that changes it.

lum keeps one config folder, the one it installed into last. In another (a different `$MPV_HOME`) it has installed nothing, so `update` and `uninstall` fail there instead of deleting by path, and an `install` there replaces the record.

A script's state is `installed`, `missing` (lum installed it and files are gone), `unmanaged` (its files are there, but lum did not install them) or `not installed`.

## Settings

lum owns these keys and leaves every other line alone (ADR-0026, ADR-0027). The files are created when they do not exist.

| File | Keys |
| --- | --- |
| `mpv.conf` | `border=no` and `osd-bar=no`, since uosc draws its own title bar and controls; `wayland-edge-pixels-pointer=32` on Linux, the resize band; `hwdec` (`vaapi` on Linux, `videotoolbox` on macOS); `keepaspect-window=no`, so the window manager decides the size and mpv letterboxes in it; `video-sync=display-resample`, which keeps uosc smooth; `demuxer-max-bytes=300MiB` and `demuxer-max-back-bytes=100MiB`, a stream cache twice mpv's 150 and 50 MiB, filled only as a stream plays; `ytdl-format=bv*[height<=?1440]+ba/b[height<=?1440]/b`, YouTube at most 1440p; `image-display-duration=inf`, `autocreate-playlist=same` and `reset-on-next-file`, and the profiles of image mode |
| `input.conf` | uosc's bindings: `MBTN_RIGHT` and `menu` open its menu, `>` and `<` go to the next and previous file, `o` opens a file, `p` the playlist, `s` and `a` the subtitle and audio menus, `tab` the progress bar; and the `image` section |
| `script-opts/playlist_view.conf` | the gallery's keys: `FLAG=m` and `REMOVE=D`, as in nsxiv, and `RANDOM=`, so `r` picks no random image; `mouse_support=no`; `thumbnail_size`, square |
| `script-opts/status_line.conf` | `enabled=no`: image mode turns the status line on |
| `script-opts/uosc.conf` | on Linux only, `window_border_size=32` and `opacity=border=0`, which keep uosc's controls out of the resize band |

The settings editor of `lum apps` (`src/apps/settings.rs`) reads these files through two dialects, described in `src/apps/README.md`. Options before the first `[profile]` of `mpv.conf` are in a section named `""`. A missing option is added after the last of them, never inside a profile, and an option that is in a profile and not before it counts as missing. A binding of an input section is a line `KEY {section} command`, apart from the key's other bindings: lum owns `h {image}` and leaves the user's `h` alone.

## Storage

- state: `config_dir()/mpv-state.json`, in lum's config folder like `apps-state.json`.
- staging: `.lum-mpv-*` inside the mpv config folder (the system's temporary folder for `--dry-run`), removed when the command ends.

## Tests

Integration tests in `tests/mpv_cli.rs` run without network access. `LUM_MPV_TEST_ARCHIVE_<NAME>` points at a `.tar.gz` in place of a script's repository, with its checksum standing in for the commit, so a changed file is a new commit. `MPV_HOME` and the XDG variables keep everything in a temporary folder. The tests set the sources to files that do not exist, so a command that fetches when it should not fails. Unpacking, the archive path rules and both settings dialects have unit tests. Image mode itself, the profiles switching and the keys doing what the table says, needs a real mpv and has no test. Try it in a scratch folder: with `MPV_HOME` and `XDG_CONFIG_HOME` pointing into it, `lum mpv install` leaves the real setup and lum's record of it alone.
