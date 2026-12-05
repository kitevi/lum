pub mod args;
pub mod rss;

use std::path::Path;

use anyhow::{Context, Result};

use crate::cli::YtCommand;

pub fn run(command: YtCommand) -> Result<()> {
    // lum never downloads yt-dlp or ffmpeg: a missing one stops the command
    // before it does anything (ADR-0036).
    let yt_dlp =
        which::which("yt-dlp").context("yt-dlp not found on PATH; install it to use lum yt")?;

    match command {
        YtCommand::Audio { urls } => {
            let args = args::audio_args();
            let dest_dir = output_dirs::audio_dir();
            let urls = expand_urls(urls)?;
            run_yt_dlp(&yt_dlp, &args, &dest_dir, &urls)
        }
        YtCommand::Video { height, urls } => {
            // yt-dlp runs ffmpeg from PATH to merge video and audio.
            which::which("ffmpeg").context(
                "ffmpeg not found on PATH; lum yt video needs it to merge video and audio",
            )?;
            let args = args::video_args(height);
            let dest_dir = output_dirs::video_dir();
            let urls = expand_urls(urls)?;
            run_yt_dlp(&yt_dlp, &args, &dest_dir, &urls)
        }
        YtCommand::Album { urls } => {
            let args = args::album_args(&urls);
            let dest_dir = output_dirs::audio_dir();
            run_yt_dlp(&yt_dlp, &args, &dest_dir, &urls)
        }
        YtCommand::Rss {
            id_only,
            videos_only,
            urls,
        } => {
            for raw_url in &urls {
                let channel_id = rss::resolve_channel_id(&yt_dlp, raw_url)?;
                // NOTE: resolve_channel_id only returns validated IDs, so the None
                // cases below are defensive (reachable only if validation changes).
                let line = match (videos_only, id_only) {
                    (true, true) => {
                        rss::videos_only_playlist_id(&channel_id).with_context(|| {
                            format!("invalid channel_id resolved for {raw_url}: {channel_id}")
                        })?
                    }
                    (true, false) => rss::videos_only_feed_url(&channel_id).with_context(|| {
                        format!("invalid channel_id resolved for {raw_url}: {channel_id}")
                    })?,
                    (false, true) => channel_id,
                    (false, false) => rss::channel_feed_url(&channel_id),
                };
                println!("{line}");
            }
            Ok(())
        }
    }
}

/// The URLs to download. An argument that names an existing file is read as
/// a list of URLs, one per line; anything else is a URL for yt-dlp. As with
/// yt-dlp's own `-a`, blank lines and lines starting with `#`, `;` or `]`
/// in a list are ignored.
fn expand_urls(args: Vec<String>) -> Result<Vec<String>> {
    let mut urls = Vec::new();
    for arg in args {
        let path = Path::new(&arg);
        if !arg.contains("://") && path.is_file() {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("failed to read {}", path.display()))?;
            urls.extend(
                text.lines()
                    .map(str::trim)
                    .filter(|line| !line.is_empty() && !line.starts_with(['#', ';', ']']))
                    .map(str::to_owned),
            );
        } else if !arg.contains("://") && arg.contains(['/', '\\']) {
            // Looks like a path, not a URL or a bare video ID: a typo'd file
            // name would otherwise surface as yt-dlp's "not a valid URL".
            anyhow::bail!("{arg} is neither a URL nor an existing file");
        } else {
            urls.push(arg);
        }
    }
    if urls.is_empty() {
        anyhow::bail!("no URLs found in the arguments");
    }
    Ok(urls)
}

/// Runs yt-dlp once per URL, in order, and stops at the first that fails.
fn run_yt_dlp(
    binary: &Path,
    extra_args: &[String],
    dest_dir: &Path,
    urls: &[String],
) -> Result<()> {
    std::fs::create_dir_all(dest_dir)?;

    // Pass through stdio so yt-dlp owns the terminal experience
    use std::process::Stdio;
    for url in urls {
        let status = std::process::Command::new(binary)
            .args(extra_args)
            .arg("-P")
            .arg(dest_dir)
            .arg(url)
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()?;
        if !status.success() {
            anyhow::bail!("yt-dlp exited with code {:?} for {url}", status.code());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::expand_urls;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn write_list(dir: &tempfile::TempDir, content: &str) -> String {
        let file = dir.path().join("urls.txt");
        std::fs::write(&file, content).unwrap();
        file.to_str().unwrap().to_owned()
    }

    #[test]
    fn plain_urls_pass_through() {
        assert_eq!(
            expand_urls(args(&["https://x.com/1", "dQw4w9WgXcQ"])).unwrap(),
            ["https://x.com/1", "dQw4w9WgXcQ"]
        );
    }

    #[test]
    fn existing_file_lines_become_urls_in_order() {
        let dir = tempfile::tempdir().unwrap();
        let file = write_list(
            &dir,
            "# a comment\nhttps://x.com/1\n\n  https://x.com/2  \n; yt-dlp comment\n",
        );
        assert_eq!(
            expand_urls(vec![file]).unwrap(),
            ["https://x.com/1", "https://x.com/2"]
        );
    }

    #[test]
    fn urls_and_files_keep_their_argument_order() {
        let dir = tempfile::tempdir().unwrap();
        let file = write_list(&dir, "https://x.com/from-file\n");
        assert_eq!(
            expand_urls(vec![
                "https://x.com/before".into(),
                file,
                "https://x.com/after".into()
            ])
            .unwrap(),
            [
                "https://x.com/before",
                "https://x.com/from-file",
                "https://x.com/after"
            ]
        );
    }

    #[test]
    fn every_comment_marker_yt_dlp_knows_is_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let file = write_list(&dir, "#hash\n;semicolon\n]bracket\nhttps://x.com/1\n");
        assert_eq!(expand_urls(vec![file]).unwrap(), ["https://x.com/1"]);
    }

    #[test]
    fn a_file_with_only_comments_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let file = write_list(&dir, "#only a comment\n");
        assert!(expand_urls(vec![file]).is_err());
    }

    #[test]
    fn no_arguments_is_an_error() {
        assert!(expand_urls(vec![]).is_err());
    }

    #[test]
    fn a_path_that_does_not_exist_is_an_error_naming_it() {
        let err = expand_urls(args(&["some/dir/no-such-file.txt"]))
            .unwrap_err()
            .to_string();
        assert!(err.contains("no-such-file.txt"), "{err}");
    }
}

mod output_dirs {
    use std::path::PathBuf;

    pub fn audio_dir() -> PathBuf {
        if let Some(dirs) = directories::UserDirs::new()
            && let Some(audio) = dirs.audio_dir()
        {
            return audio.to_path_buf();
        }
        crate::paths::home_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("Music")
    }

    pub fn video_dir() -> PathBuf {
        if let Some(dirs) = directories::UserDirs::new()
            && let Some(video) = dirs.video_dir()
        {
            return video.to_path_buf();
        }
        crate::paths::home_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("Movies")
    }
}
