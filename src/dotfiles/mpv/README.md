# mpv's Configuration

`lum configuration install mpv` gives mpv uosc and thumbfast for video, SponsorBlock and a stream cache for YouTube, and for images an image mode with nsxiv's keys and a gallery. How the command works is in [`../README.md`](../README.md).

mpv itself comes from the package manager on Linux and from `lum homebrew install` on macOS; `lum mise install` provides the ffmpeg and Python 3 its scripts need. Without mpv on `PATH`, `install` and `update` fail before changing anything and `list` says `unavailable`. Image mode needs mpv 0.40 or newer, the gallery needs ffmpeg and SponsorBlock needs `python3`; lum names those that are not on `PATH`. Linux and macOS only.

## Config Folder

`$MPV_HOME`, else `mpv` in `$XDG_CONFIG_HOME` or `~/.config`. That is where mpv looks, and on macOS too, not `~/Library`. Unless `$MPV_HOME` is set, mpv also reads `/etc/mpv` and `~/.mpv`, its folder before version 0.5. lum looks at neither, so whatever is there adds to this setup.

Everything in the folder is configuration but what mpv and SponsorBlock write themselves:

- `scripts/sponsorblock_shared/sponsorblock.txt` is the ID SponsorBlock submits segments and votes under. It makes another when that is gone, but not the same. After `lum configuration uninstall mpv` it is all that is left, and mpv says at every start that it `Cannot find main.*` in its folder. Delete `scripts/` to give up the ID and the message.
- `watch_later/`, `watch_history.jsonl` and `command_history.txt` are where playback stopped and mpv's histories. mpv keeps them here on macOS, and in `~/.local/state/mpv` on Linux.

## Settings

`config/` holds them, with the reason beside each:

| File | Holds |
| --- | --- |
| `mpv.conf` | options for everything, and the profiles of image mode |
| `mpv.linux.conf`, `mpv.macos.conf` | what differs between the two. lum appends the right one to `mpv.conf`, so it starts with `[default]` to leave the last profile |
| `input.conf` | keys for uosc and SponsorBlock, and the `image` section with those of image mode |
| `script-opts/playlist_view.conf` | the gallery's keys and thumbnails |
| `script-opts/status_line.conf` | keeps the status line off outside image mode |
| `script-opts/uosc.conf` | on Linux only, keeps uosc's controls out of the resize band |

## Scripts

They come from GitHub, and every `lum configuration install mpv` brings the newest commit of each:

| Part | Repository | Installed as |
| --- | --- | --- |
| `uosc` | `tomasklaen/uosc` | `src/uosc/` as `scripts/uosc/`, and its two fonts in `fonts/` |
| `thumbfast` | `po5/thumbfast` | `thumbfast.lua` as `scripts/thumbfast.lua` |
| `gallery-view` | `occivink/mpv-gallery-view` | `scripts/playlist-view.lua` and `script-modules/gallery.lua` as they are, and `scripts/gallery-thumbgen.lua` four times, as `scripts/gallery-thumbgen-1.lua` to `-4.lua`: each copy makes thumbnails beside the others |
| `image-viewer` | `occivink/mpv-image-viewer` | `scripts/status-line.lua` only; mpv does the rest itself |
| `sponsorblock` | `po5/mpv_sponsorblock` | `sponsorblock.lua` and `sponsorblock_shared/` as they are, in `scripts/` |

uosc comes without its helper, ziggy, which upstream builds for releases only: searching subtitles from uosc's menu needs it, and uosc's clipboard falls back to it where mpv has no clipboard of its own.

SponsorBlock keeps its own options: it skips sponsor segments and marks intros, outros, self-promotion and the like as chapters. `g` marks where a segment starts and ends, `G` submits it, and `h` `H` vote on one. `input.conf` binds `g` once more, since the gallery's script claims it too, and without that line it would go to whichever of the two loads last. Image mode has other uses for all four.

## Image Mode

mpv shows videos, songs and images from one config folder. Four profiles in `mpv.conf` switch it into image mode when a file shows as an image, a still that is not a song's cover art or an animated GIF, WebP or PNG, and back out for a video or a song:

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

lum turns the border off, so nothing outside the window takes a press. Under Wayland, mpv resizes from a band inside the window instead: a left press within 32 pixels of an edge resizes it, and any other press moves it. The band is 16 pixels by default, and uosc's timeline and window buttons covered it where they reach an edge, so lum widens it and starts uosc's controls past it, behind a border that draws nothing. Fullscreen and maximized windows have neither, and mpv shows no resize cursor before the press. Under X11 the band does nothing while uosc's controls stay in from the edge. macOS has no band: its window resizes from the system's own thin edge, like any other, and lum writes neither setting there.

## Tests

Image mode, with its profiles switching and its keys doing what the table says, needs a real mpv and has no test. Try it in a scratch folder: with `MPV_HOME` pointing there, both `lum configuration install mpv` and `mpv` leave your own setup alone.
