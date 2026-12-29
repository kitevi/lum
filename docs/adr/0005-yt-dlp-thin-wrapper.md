# yt-dlp Thin Wrapper

Status: Accepted. ADR-0036 removed the download of yt-dlp and ffmpeg, which come from `$PATH` only, and ADR-0037 raises the default height.

Lum's `yt` subcommand shells out to `yt-dlp` as a thin wrapper, constructing args for four user-facing commands (`audio`, `video`, `album`, `rss`): the first three map to audio, video, and album/playlist downloads, and `rss` resolves a link to its channel feed (ADR-0013). aria2c is dropped entirely — yt-dlp's native `--concurrent-fragments 8` replaces it since YouTube uses DASH/HLS fragments where aria2c's per-file split settings were ineffective. Output directories are set via yt-dlp's `-P` flag rather than `chdir`. Video quality defaults to `bestvideo[height<=1080]+bestaudio/best` with an optional `--height` flag instead of probing display resolution. `--replace-in-metadata` regex passes clean YouTube title junk. There is no default rate limit, no `--embed-*` post-processing, and no `--tmp` debug flag.
