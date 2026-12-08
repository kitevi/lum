# lum mpv Shows Images in an Image Mode With nsxiv's Keys

## Status

Accepted. Builds on ADR-0039, which installs mpv's scripts, and on ADR-0026 and ADR-0027, which own settings line by line. Its `reset-on-next-file` consequence is amended by ADR-0042.

## Context

The aim is to view images and read manga in mpv the way nsxiv works: its keys, a thumbnail grid, marks. The usual recipe is a second config folder, `mvi`, run as `mpv --config-dir=~/.config/mvi`, holding mpv-image-viewer's scripts, mpv-gallery-view for the grid, mpv-manga-reader, and `autoload.lua` to load the folder. Since 0.40, mpv itself does much of what mpv-image-viewer did: its `positioning` script pans by an amount, pans along with the cursor and zooms where the cursor is, `autocreate-playlist` loads the folder, `video-unscaled=downscale-big` shows an image at its own size unless it is too big, and `video-recenter` centers an image smaller than the window.

## Decision

- **One config folder, with an image mode.** Auto profiles in `mpv.conf` switch mpv into image mode when a file shows as an image (a still that is not a song's cover, or an animated GIF, WebP or PNG) and back for a video or a song. The plain `mpv` a file manager runs opens images in image mode, where a second folder would need an alias or a desktop entry of its own on each OS. uosc, thumbfast and the user's settings serve both modes, and nothing is installed twice.
- **Image mode's keys are the `image` input section.** `input.conf` binds `KEY {image} command`, and two profiles turn the section on and off with `enable-section` and `disable-section`, run by `input-commands`. The keys stay lines a user reads and overrides, and videos keep mpv's and uosc's keys. mpv's manual calls `enable-section` deprecated except for mpv's own use, but has nothing else to switch bindings from a config file; should it go, image mode loses its keys and it shows at once.
- **A flag carries image mode from one file to the next.** Between two files there is no track for a profile to look at. `user-data/lum/image` remembers the mode, so image mode does not drop out and come back at every image. It is set to `0` rather than deleted: the profiles saw a deletion late, and the end of a video then switched image mode on.
- **mpv's own features before scripts.** From mpv-image-viewer lum installs only `status-line.lua`; `autoload.lua` is not needed.
- **The gallery is mpv-gallery-view's `playlist-view`**, with its worker installed four times so thumbnails are made four at a time. ffmpeg makes them, from `PATH` (ADR-0036). Its keys to mark and drop an image are nsxiv's, `m` and `D`, and its thumbnails square like nsxiv's, where its own are wide and leave a page small.
- **No manga reader.** nsxiv has none: pages are read one at a time with `n` and `p` like any images, and a `.cbz` opens as its pages. mpv-manga-reader's spreads and continuous strip are not worth a second set of keys over image mode's, and its strip fails on pages of odd width.
- **The keys are nsxiv's image mode keys**, where `input.conf` can express them: there are no counts, no `e` and `E` to fit the width or the height, no `Ctrl-6`, no `Ctrl-x` key handler, no marks outside the gallery and no thumbnail sizes.
- **The mouse only drags the window.** Image mode is run from the keyboard, as nsxiv's keys allow, so the mouse's buttons and wheel do nothing there, in the gallery too, and a click meant to move the window cannot turn the page. The `image` section is turned on with `allow-vo-dragging`, since mpv starts no window drag over a section without it.

## Consequences

- Three global settings change videos too: `autocreate-playlist=same` lists the folder's videos when one is opened, `reset-on-next-file` starts each file centered, upright and unflipped (the zoom is kept, ADR-0042), and `image-display-duration=inf` keeps a single image until the next is asked for.
- The settings editor's `input.conf` dialect learns input sections: `h {image}` is a key of its own, apart from `h`.
- A file of a repository can be installed under several names.
- Image mode needs mpv 0.40 or newer, for `positioning` and `video-recenter`.
- Thumbnails are kept in `~/.cache/thumbnails/mpv-gallery`, which lum does not own, so `uninstall` leaves them.
- How image mode behaves needs a real mpv to check; the tests cover the files lum writes.
