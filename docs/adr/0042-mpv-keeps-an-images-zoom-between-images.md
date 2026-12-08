# lum mpv Keeps an Image's Zoom for the Images After It

## Status

Accepted. Amends the `reset-on-next-file` consequence of ADR-0040.

## Context

Image mode set `reset-on-next-file=video-zoom,panscan,video-align-x,video-align-y,video-rotate,vf` (ADR-0040): every file started unzoomed, centered, upright and unflipped. Reading a folder of pages at a zoom set with `+` meant setting it again for every page. mpv keeps an option between the files of one run unless it is listed there, so leaving the zoom out keeps it for the next image, and it is gone when mpv closes.

## Decision

- **`video-zoom` is not reset on a file change.** An image opens at the zoom of the one before it. `=`, `w`, `W` and `F` still take the zoom off, for the images after them too.
- **Leaving image mode takes the zoom off.** The `[non-image]` profile sets `video-zoom=0`, so a video or a song that follows an image starts as mpv starts it. A video has no key to undo an image's zoom with.

## Consequences

- Each file still starts centered, upright and unflipped, and without `panscan`.
- A video keeps its zoom for the videos after it, as mpv does by default; the global `reset-on-next-file` no longer says otherwise.
- The zoom lasts as long as mpv does, with one exception outside lum's settings: `save-position-on-quit`, which lum does not set, writes it to a watch-later file, and it comes back with the file.
