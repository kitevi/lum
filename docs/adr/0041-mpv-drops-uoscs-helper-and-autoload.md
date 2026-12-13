# lum mpv Drops uosc's Helper and Autoload

## Status

Accepted. Supersedes the helper of ADR-0039, and builds on ADR-0040. Its **No uosc options** point is amended by ADR-0044.

## Context

lum took uosc's helper, ziggy, from uosc's newest release, apart from the commit of its scripts (ADR-0039), and set `autoload=yes` in uosc's options. The helper was the only thing lum took from a release. It cost a download of its own, a build per OS and CPU, a version of its own in `mpv-state.json` and in `status`, and tests for all of that. uosc needs it to search and download subtitles from its menu, and for the clipboard where mpv has none of its own. Image mode turned on mpv's `autocreate-playlist=same` (ADR-0040), which lists the folder when a file is opened: the job uosc's autoload did.

## Decision

- **No helper.** lum installs uosc's scripts and fonts, and nothing from its releases. uosc runs without ziggy; searching subtitles from its menu shows an error instead.
- **No uosc options.** lum does not own `script-opts/uosc.conf`; mpv's `autocreate-playlist` lists the folder.

## Consequences

- Everything lum installs comes from a commit. `mpv-state.json` holds no release, and `status` shows no helper.
- mpv closes after the last file of a folder, as it does by default; uosc's autoload had turned `keep-open` on. A video alone of its kind in its folder no longer goes on to the folder's next file of another kind.
- An earlier install keeps its helper and its `autoload=yes` line, which lum no longer tracks or owns: `update` and `uninstall` leave both, and they go by hand.
