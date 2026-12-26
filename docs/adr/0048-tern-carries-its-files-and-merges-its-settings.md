# lum tern Carries Its Files and Merges Tern's Settings

## Status

Accepted. Builds on ADR-0034, which shapes the commands, and adds `outdated` to its states. Departs from ADR-0026 and ADR-0027, which edit settings line by line while the app is closed, and from ADR-0039, which fetches what it installs and records it.

## Context

Tern's setup was a folder kept by hand on one Linux machine: a `settings.json`, a theme and three plugins, on top of a font from `lum fonts`. Other machines should get the same one, on Linux, macOS and Windows, and from now on it is only changed through lum.

Unlike mpv's scripts, the theme and the plugins have no upstream: they were written for this setup. Tern installs a plugin from a git address (`tern plugin install`), but no theme and no settings, and has no way to copy a setup.

Tern keeps in `settings.json` only what differs from its defaults. The keys and their meaning are the same on every OS. The file also holds what is no setup, such as the environment of agents, tokens included. Every window has all of it in memory and writes the whole file, without comments, with each change. It reads the file only when it opens, when it is told to and when another window saves.

## Decision

- **lum carries the files.** They lie in `src/tern/config/` as they do in Tern's folder, and are built into lum. A repository of their own would be one more thing to keep, and lum would have to fetch it. An install needs the network only for the font.
- **What lum has is lum's.** A file or setting that differs is from an older lum, or a change that was not made in lum. So `install` replaces it without asking, `status` calls the part `outdated`, and `uninstall` removes it. lum has the text at hand and compares it, so it needs no record. `lum mpv` keeps one because it cannot tell upstream's files from others.
- **`settings.json` is parsed and merged.** Replacing it would lose what is not lum's. Editing line by line saves comments and layout, and Tern leaves neither. lum puts its keys over the file's as a JSON merge patch (`json-patch`), in which `null` removes a key. That is also how lum takes back a setting it used to have.
- **lum writes while Tern runs, and tells its windows.** ADR-0026 refuses, since the app would overwrite the change. But lum is mostly run in the terminal it is setting up. So it writes, then has the windows read the file again, through Tern's own `tern ctl`. It does so on every install, since a window may be older than a file that is already right.
- **lum never restarts Tern.** `tern restart` would do the same from anywhere, and the programs in Tern go on. But it closes and opens every window, so lum only names it: when it reached no window, and after a new font.
- **One settings file for every OS.** Nothing in it differs between them. `font_family` is a list from which Tern takes the first font there is: DMCA Sans Serif, else Menlo on macOS, Consolas on Windows and Tern's own font on Linux. A font that does not install is a note, not a failure. Shortcuts do differ, and stay Tern's own.
- **lum does not install Tern.** On Arch Linux it comes from the AUR, and elsewhere from its own installer. It is not in `lum apps`, which does not touch an app while it runs, because a part of Tern always does.

## Consequences

- A change made in Tern to something lum has is gone with the next `lum tern install`. To last, it goes into `src/tern/config/`.
- `lum tern uninstall` goes back to Tern's defaults, not to what was set before lum.
- What lum stops having stays on the machines that have it, unless it is a setting that became `null`. `lum tern status` names it.
- After an install outside Tern, an open window can still save its old settings over lum's. `lum tern status` shows it, and another `install` puts it right.
- The setup is as public as lum's repository.
- `fc-cache` runs without `-v`, for `lum fonts` too, since its list of folders hid what lum said.
