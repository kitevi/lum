# mpv Skips Sponsors with po5's SponsorBlock

## Status

Accepted. ADR-0049 says how scripts are installed.

## Context

mpv plays YouTube through yt-dlp, and nothing in lum's setup skipped sponsored segments. lum installs scripts from GitHub only. The SponsorBlock scripts for mpv on GitHub are po5's `mpv_sponsorblock`, the most used by far and by thumbfast's author, which makes its requests through Python 3, and a few pure Lua forks with little use, some of them unmaintained. The pure Lua `mpv_sponsorblock_minimal` lives on Codeberg and nixnet, which lum does not fetch from.

## Decision

- **po5's `mpv_sponsorblock`.** lum installs `sponsorblock.lua` and `sponsorblock_shared/` from the newest commit, like the other scripts.
- **Its own defaults.** lum sets none of its options: it skips sponsor segments, marks the other categories as chapters, and asks the server, not a local database.
- **`g` is SponsorBlock's.** The gallery's script binds it too, and of the two the one that loads last gets it, which differed from run to run. So `input.conf` gives it to SponsorBlock, and the gallery opens in image mode only, with `Enter` (ADR-0040).
- **Python is the user's.** As with mpv and ffmpeg, `install` notes a missing `python3` and installs anyway.

## Consequences

- Skipping needs `python3` on `PATH`; without it the script fails quietly and videos play whole.
- Its `g` `G` `h` `H` bindings apply to videos. Image mode's input section covers them while an image shows.
- Upstream's last commit is from early 2023. If it stops working, a Lua script on GitHub can take its place by changing its part in `src/dotfiles/mpv/mod.rs`.
