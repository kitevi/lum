# yt Downloads One URL per yt-dlp Run

Status: Accepted.

## Context

`lum yt audio` and `lum yt video` gave yt-dlp every URL in one invocation. That downloads them one after another, but yt-dlp's own error handling decides what happens next: on some errors it skips the rest of the batch with "exiting" and on others it keeps going with the next URL, so a bad URL in the middle gives a different result each time.

The request was a plaintext file of URLs to download in order. yt-dlp has `--batch-file` for exactly that, and it would have been the least code.

## Decision

`audio` and `video` accept URLs and files in any mix. An argument that is an existing file (and has no `://`) is a list with one URL per line, where blank lines and lines starting with `#`, `;` or `]` are ignored. There is no `--file` flag: a URL is never an existing file, so the argument itself says which it is. lum reads the files itself and runs yt-dlp once per URL, in order, stopping at the first failure with an error that names the URL.

## Consequences

- A failing download stops the queue, and the error says which URL failed. Rerunning the command skips nothing on its own, so comment out the lines already downloaded.
- A path-like argument that is not an existing file is an error before yt-dlp runs. A bare name with no separator (such as a video ID) is still passed to yt-dlp.
- `album` and `rss` do not take files: an album is one download of many tracks, and `rss` prints one line per link and already stops at its first failure.
- The yt-dlp arguments for each download are unchanged, and `--height` applies to every video in the file.
