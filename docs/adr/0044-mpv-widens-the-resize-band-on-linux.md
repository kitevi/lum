# lum mpv Widens the Resize Band on Linux

## Status

Accepted. Amends ADR-0041, which left uosc's options alone.

## Context

lum turns mpv's border off, since uosc draws the title bar, so nothing outside the window takes a press. Under Wayland, mpv resizes from a band inside the window instead: a left press within `wayland-edge-pixels-pointer` pixels of an edge, 16 by default, resizes the window, and any other press moves it once the mouse travels a few pixels. Sixteen pixels proved hard to hit, the more so as mpv shows no resize cursor before the press (mpv issues 11646 and 17711).

uosc took the band over where its controls reach an edge: its timeline along the bottom, both bottom corners with it, and its window buttons in the top-right corner, as its volume slider would with a wider band. Over them uosc keeps the press, and mpv starts neither a resize nor a move.

macOS has no such band. mpv keeps a resizable window there and only hides the title bar, so the window resizes from the system's own thin edge, as any other does; mpv's drag only moves it, and no option widens the edge. A script cannot start a resize, only set the window's size as the mouse moves, and on macOS mpv applies a new size around the window's center, so the edge would not follow the mouse. Under X11, mpv has no band either.

## Decision

- **A 32-pixel band.** `wayland-edge-pixels-pointer=32` in `mpv.conf`, twice mpv's default.
- **uosc's controls past it.** `window_border_size=32` and `opacity=border=0` in `script-opts/uosc.conf`: uosc starts its title bar, timeline and volume slider 32 pixels in, behind a border that draws nothing, so the band works along every edge and in every corner.
- **Linux only.** macOS builds of mpv lack the option and would report it at every start, and the inset would take room with no band to free. lum writes neither there.
- **No resizing from a script.** On macOS it could only grow the window around its center, and under Wayland mpv's band already resizes through the compositor.

## Consequences

- In a window, uosc's controls sit 32 pixels in from the edges. Fullscreen and maximized windows have neither the band nor the inset.
- lum owns uosc's whole `opacity` line: any other value is drift, and the next `install` or `update` puts `border=0` back.
- Nothing shows where the band is until mpv draws a resize cursor.
- Under X11 the band does nothing and the inset stays, since lum writes the files without knowing the session.
- macOS resizes as before, from the system's edge.
