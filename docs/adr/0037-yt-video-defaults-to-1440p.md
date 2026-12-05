# yt video Defaults to 1440p

Status: Accepted. Changes the default ceiling in ADR-0005.

## Context

`lum yt video` capped video at 1080p by default (`bestvideo[height<=1080]+bestaudio/best[height<=1080]/best`), with `--height` to raise or lower the cap. The cap kept files small. YouTube serves 1080p in AVC, VP9 and AV1, but yt-dlp's default order does not favour AVC: on a video that offers all three it picks AV1, so even at 1080p the AVC copy was not what the cap delivered.

## Decision

`lum yt video` caps video at 1440p by default. `--height N` still caps both the merged and the single-file choices at N. Below the cap lum takes the best quality without regard for file size or format: the best video of any codec, merged with the best audio of any codec.

## Consequences

- The default selector is `bestvideo[height<=1440]+bestaudio/best[height<=1440]/best`. On YouTube, 1440p comes as VP9 or AV1 only, which some players and editors do not play. Neither does `--height 1080` guarantee an AVC file, for the reason above; a compatible copy needs yt-dlp's `-S vcodec:h264` or similar, which lum does not pass.
- Audio stays `bestaudio` for `video`, `audio` and `album`: the best YouTube offers is about 128 kb/s whichever codec it comes in, so there is no better track to ask for.
- A 2160p source is still capped at 1440p. `--height 2160` takes it.
- The 1080p default documented in ADR-0005 is now 1440p. Everything else in ADR-0005 stands.
