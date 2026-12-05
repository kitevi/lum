use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;
use tempfile::TempDir;

fn lum_with_empty_path(home: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("PATH", ""); // ensure yt-dlp and ffmpeg are not found on PATH
    cmd
}

/// Create a fake yt-dlp binary on PATH so we can test ffmpeg check.
fn lum_with_fake_ytdlp(home: &TempDir) -> Command {
    let bin_dir = home.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();

    // Write a script that exits 0 so `which` finds it
    let yt_dlp_path = bin_dir.join("yt-dlp");
    #[cfg(unix)]
    {
        std::fs::write(&yt_dlp_path, "#!/bin/sh\nexit 0\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&yt_dlp_path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("PATH", &bin_dir);
    cmd
}

fn lum_with_fake_ytdlp_and_ffmpeg(home: &TempDir) -> Command {
    let bin_dir = home.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();

    let yt_dlp_path = bin_dir.join("yt-dlp");
    let ffmpeg_path = bin_dir.join("ffmpeg");
    #[cfg(unix)]
    {
        std::fs::write(&yt_dlp_path, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::write(&ffmpeg_path, "#!/bin/sh\nexit 0\n").unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&yt_dlp_path, std::fs::Permissions::from_mode(0o755)).unwrap();
        std::fs::set_permissions(&ffmpeg_path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("PATH", &bin_dir);
    cmd
}

#[test]
fn yt_fails_when_yt_dlp_not_found() {
    let home = TempDir::new().unwrap();

    for command in ["audio", "video", "album", "rss"] {
        lum_with_empty_path(&home)
            .args(["yt", command, "https://example.com/video"])
            .assert()
            .failure()
            .stderr(predicates::str::contains("yt-dlp not found on PATH"));
    }
}

#[test]
fn yt_video_uses_ffmpeg_from_path() {
    let home = TempDir::new().unwrap();

    lum_with_fake_ytdlp_and_ffmpeg(&home)
        .args(["yt", "video", "https://example.com/video"])
        .assert()
        .success();
}

#[test]
fn yt_audio_requires_at_least_one_url() {
    let home = TempDir::new().unwrap();

    lum_with_empty_path(&home)
        .args(["yt", "audio"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("required"));
}

#[test]
fn yt_video_requires_at_least_one_url() {
    let home = TempDir::new().unwrap();

    lum_with_empty_path(&home)
        .args(["yt", "video"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("required"));
}

#[test]
fn yt_album_requires_at_least_one_url() {
    let home = TempDir::new().unwrap();

    lum_with_empty_path(&home)
        .args(["yt", "album"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("required"));
}

#[test]
fn yt_rejects_unknown_subcommand() {
    let home = TempDir::new().unwrap();

    lum_with_empty_path(&home)
        .args(["yt", "download"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("download").or(predicates::str::contains("subcommand")));
}

#[test]
fn yt_audio_does_not_require_ffmpeg() {
    let home = TempDir::new().unwrap();

    // yt-dlp is available (fake), but ffmpeg is not. Audio should still run.
    lum_with_fake_ytdlp(&home)
        .args(["yt", "audio", "https://example.com/video"])
        .assert()
        .success();
}

#[test]
fn yt_video_fails_when_ffmpeg_not_found() {
    let home = TempDir::new().unwrap();

    // yt-dlp is available (fake), but ffmpeg is not. Video needs ffmpeg for muxing.
    lum_with_fake_ytdlp(&home)
        .args(["yt", "video", "https://example.com/video"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("ffmpeg not found on PATH"));
}

#[test]
fn yt_video_accepts_height_flag() {
    let home = TempDir::new().unwrap();

    lum_with_fake_ytdlp(&home)
        .args([
            "yt",
            "video",
            "--height",
            "2160",
            "https://example.com/video",
        ])
        .assert()
        .failure()
        // Should fail because ffmpeg missing, not because --height is invalid
        .stderr(predicates::str::contains("ffmpeg not found on PATH"));
}

/// Fake yt-dlp and ffmpeg that exit 0, where yt-dlp appends every argument
/// it is given to `log_file`, one per line; `failing_url` makes it exit 2.
fn lum_with_logging_download_tools(
    home: &TempDir,
    log_file: &std::path::Path,
    failing_url: Option<&str>,
) -> Command {
    let bin_dir = home.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();

    let mut script = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\n",
        log_file.display()
    );
    if let Some(failing) = failing_url {
        script.push_str(&format!("case \"$*\" in *{failing}*) exit 2;; esac\n"));
    }
    script.push_str("exit 0\n");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        for name in ["yt-dlp", "ffmpeg"] {
            let path = bin_dir.join(name);
            std::fs::write(&path, &script).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
    }

    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("PATH", &bin_dir);
    cmd
}

fn urls_logged(log_file: &std::path::Path) -> Vec<String> {
    let logged = std::fs::read_to_string(log_file).unwrap();
    logged
        .lines()
        .filter(|line| line.starts_with("http"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn yt_video_downloads_urls_from_a_file_one_at_a_time_in_order() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");
    let file = home.path().join("urls.txt");
    std::fs::write(
        &file,
        "# queued\nhttps://example.com/first\n\nhttps://example.com/second\n",
    )
    .unwrap();

    lum_with_logging_download_tools(&home, &log, None)
        .args(["yt", "video"])
        .arg(&file)
        .assert()
        .success();

    // One yt-dlp run per URL, so the URL is the last argument of each run.
    assert_eq!(
        urls_logged(&log),
        ["https://example.com/first", "https://example.com/second"]
    );
}

#[test]
fn yt_audio_downloads_urls_from_a_file() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");
    let file = home.path().join("urls.txt");
    std::fs::write(&file, "https://example.com/song\n").unwrap();

    lum_with_logging_download_tools(&home, &log, None)
        .args(["yt", "audio"])
        .arg(&file)
        .assert()
        .success()
        .stderr(predicates::str::is_empty());

    assert_eq!(urls_logged(&log), ["https://example.com/song"]);
}

#[test]
fn yt_files_and_urls_download_in_argument_order() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");
    let file = home.path().join("urls.txt");
    std::fs::write(&file, "https://example.com/from-file\n").unwrap();

    lum_with_logging_download_tools(&home, &log, None)
        .args(["yt", "video"])
        .arg("https://example.com/from-args")
        .arg(&file)
        .assert()
        .success();

    assert_eq!(
        urls_logged(&log),
        [
            "https://example.com/from-args",
            "https://example.com/from-file"
        ]
    );
}

#[test]
fn yt_file_stops_at_the_first_failing_url() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");
    let file = home.path().join("urls.txt");
    std::fs::write(
        &file,
        "https://example.com/good\nhttps://example.com/bad\nhttps://example.com/never\n",
    )
    .unwrap();

    lum_with_logging_download_tools(&home, &log, Some("example.com/bad"))
        .args(["yt", "video"])
        .arg(&file)
        .assert()
        .failure()
        .stderr(
            predicates::str::contains("yt-dlp exited with code")
                .and(predicates::str::contains("https://example.com/bad")),
        );

    assert_eq!(
        urls_logged(&log),
        ["https://example.com/good", "https://example.com/bad"]
    );
}

#[test]
fn yt_file_that_does_not_exist_is_an_error_naming_it() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");

    lum_with_logging_download_tools(&home, &log, None)
        .args(["yt", "video"])
        .arg(home.path().join("missing.txt"))
        .assert()
        .failure()
        .stderr(predicates::str::contains("missing.txt"));
    assert!(
        !log.exists(),
        "yt-dlp must not run when the file cannot be read"
    );
}

// --- `lum yt rss` ---

const RSS_TEST_CHANNEL_URL: &str = "https://www.youtube.com/@phoboukaideimou/videos";
const RSS_TEST_VIDEO_URL: &str = "https://www.youtube.com/watch?v=_aCA6vWGTno";
const RSS_TEST_CHANNEL_FEED: &str =
    "https://www.youtube.com/feeds/videos.xml?channel_id=UCOC7Er4tw8VhkdB2D0wz2_A\n";
const RSS_TEST_VIDEOS_ONLY_FEED: &str =
    "https://www.youtube.com/feeds/videos.xml?playlist_id=UULFOC7Er4tw8VhkdB2D0wz2_A\n";

/// Fake yt-dlp that prints a canned yt-dlp `-J` payload given as `body`,
/// ignoring its arguments.
fn lum_with_canned_ytdlp(home: &TempDir, body: &str) -> Command {
    let bin_dir = home.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();

    let yt_dlp_path = bin_dir.join("yt-dlp");
    #[cfg(unix)]
    {
        std::fs::write(&yt_dlp_path, format!("#!/bin/sh\nprintf '%s\n' '{body}'\n")).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&yt_dlp_path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("PATH", &bin_dir);
    cmd
}

#[test]
fn yt_rss_requires_at_least_one_url() {
    let home = TempDir::new().unwrap();

    lum_with_empty_path(&home)
        .args(["yt", "rss"])
        .assert()
        .failure()
        .stderr(predicates::str::contains("required"));
}

#[test]
fn yt_rss_prints_channel_feed_for_channel_url() {
    let home = TempDir::new().unwrap();

    lum_with_canned_ytdlp(&home, "{\"id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\",\"entries\":[{\"id\":\"_aCA6vWGTno\",\"channel_id\":null},{\"id\":\"IKU-3IdrWAQ\",\"channel_id\":\"NA\"}]}\n")
        .args(["yt", "rss", RSS_TEST_CHANNEL_URL])
        .assert()
        .success()
        .stdout(RSS_TEST_CHANNEL_FEED);
}

#[test]
fn yt_rss_resolves_video_url_to_same_feed() {
    let home = TempDir::new().unwrap();

    lum_with_canned_ytdlp(
        &home,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args(["yt", "rss", RSS_TEST_VIDEO_URL])
    .assert()
    .success()
    .stdout(RSS_TEST_CHANNEL_FEED);
}

#[test]
fn yt_rss_id_only_prints_bare_id() {
    let home = TempDir::new().unwrap();

    lum_with_canned_ytdlp(
        &home,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args(["yt", "rss", "--id-only", RSS_TEST_CHANNEL_URL])
    .assert()
    .success()
    .stdout("UCOC7Er4tw8VhkdB2D0wz2_A\n");
}

#[test]
fn yt_rss_videos_only_prints_playlist_feed() {
    let home = TempDir::new().unwrap();

    lum_with_canned_ytdlp(
        &home,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args(["yt", "rss", "--videos-only", RSS_TEST_CHANNEL_URL])
    .assert()
    .success()
    .stdout(RSS_TEST_VIDEOS_ONLY_FEED);
}

#[test]
fn yt_rss_videos_only_id_only_prints_playlist_id() {
    let home = TempDir::new().unwrap();

    lum_with_canned_ytdlp(
        &home,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args([
        "yt",
        "rss",
        "--videos-only",
        "--id-only",
        RSS_TEST_CHANNEL_URL,
    ])
    .assert()
    .success()
    .stdout("UULFOC7Er4tw8VhkdB2D0wz2_A\n");
}

/// Fake yt-dlp that appends every argument it receives to `log_file`, then
/// prints canned channel IDs (one per `\n` in `body`).
fn lum_with_logging_ytdlp(home: &TempDir, log_file: &std::path::Path, body: &str) -> Command {
    let bin_dir = home.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();

    let yt_dlp_path = bin_dir.join("yt-dlp");
    #[cfg(unix)]
    {
        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" >> '{}'\nprintf '%s\n' '{}'\n",
            log_file.display(),
            body
        );
        std::fs::write(&yt_dlp_path, script).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&yt_dlp_path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("PATH", &bin_dir);
    cmd
}

#[test]
fn yt_rss_rejects_playlist_without_calling_ytdlp() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");

    lum_with_logging_ytdlp(
        &home,
        &log,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args(["yt", "rss", "https://www.youtube.com/playlist?list=PL123"])
    .assert()
    .failure()
    .stdout(predicates::str::is_empty())
    .stderr(predicates::str::contains(
        "playlist links are not supported",
    ));
    assert!(!log.exists(), "yt-dlp must not be invoked for playlists");
}

#[test]
fn yt_rss_rejects_watch_with_list_as_playlist() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");

    lum_with_logging_ytdlp(
        &home,
        &log,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args([
        "yt",
        "rss",
        "https://www.youtube.com/watch?v=_aCA6vWGTno&list=PL123",
    ])
    .assert()
    .failure()
    .stderr(predicates::str::contains(
        "playlist links are not supported",
    ));
    assert!(!log.exists(), "yt-dlp must not be invoked for playlists");
}

#[test]
fn yt_rss_rejects_non_youtube_link() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");

    lum_with_logging_ytdlp(
        &home,
        &log,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args(["yt", "rss", "https://example.com/video"])
    .assert()
    .failure()
    .stdout(predicates::str::is_empty())
    .stderr(predicates::str::contains("unsupported YouTube link"));
    assert!(!log.exists(), "yt-dlp must not be invoked for bad links");
}

#[test]
fn yt_rss_rejects_multi_owner_video() {
    let home = TempDir::new().unwrap();

    lum_with_canned_ytdlp(
        &home,
        "{\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\",\"entries\":[{\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"},{\"channel_id\":\"UCAAAAAAAAAAAAAAAAAAAAAA\"}]}\n",
    )
    .args(["yt", "rss", RSS_TEST_VIDEO_URL])
    .assert()
    .failure()
    .stderr(
        predicates::str::contains("multiple owners/creators")
            .and(predicates::str::contains("direct channel link")),
    );
}

#[test]
fn yt_rss_fails_fast_and_stops_at_first_failure() {
    let home = TempDir::new().unwrap();
    let log = home.path().join("ytdlp.log");
    let good1 = "https://www.youtube.com/watch?v=goodvideo00001";
    let bad = "https://www.youtube.com/playlist?list=PL123";
    let good3 = "https://www.youtube.com/watch?v=goodvideo00003";

    lum_with_logging_ytdlp(
        &home,
        &log,
        "{\"id\":\"_aCA6vWGTno\",\"channel_id\":\"UCOC7Er4tw8VhkdB2D0wz2_A\"}\n",
    )
    .args(["yt", "rss", good1, bad, good3])
    .assert()
    .failure()
    .stdout(RSS_TEST_CHANNEL_FEED)
    .stderr(predicates::str::contains(
        "playlist links are not supported",
    ));

    let logged = std::fs::read_to_string(&log).unwrap();
    assert!(logged.contains(good1), "first URL must be resolved");
    assert!(
        !logged.contains(good3),
        "fail-fast: third URL never resolved"
    );
    assert!(!logged.contains("list=PL123"), "playlist never resolved");
}
/// Fake yt-dlp that writes `message` to stderr and exits with `code`.
fn lum_with_failing_ytdlp(home: &TempDir, code: i32, message: &str) -> Command {
    let bin_dir = home.path().join("bin");
    std::fs::create_dir_all(&bin_dir).unwrap();

    let yt_dlp_path = bin_dir.join("yt-dlp");
    #[cfg(unix)]
    {
        let script = format!("#!/bin/sh\necho {message} >&2\nexit {code}\n");
        std::fs::write(&yt_dlp_path, script).unwrap();
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&yt_dlp_path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("PATH", &bin_dir);
    cmd
}

#[test]
fn yt_rss_reports_ytdlp_failure() {
    let home = TempDir::new().unwrap();

    lum_with_failing_ytdlp(&home, 3, "channel_tab_unavailable")
        .args(["yt", "rss", RSS_TEST_CHANNEL_URL])
        .assert()
        .failure()
        .stdout(predicates::str::is_empty())
        .stderr(
            predicates::str::contains("yt-dlp exited with code")
                .and(predicates::str::contains("channel_tab_unavailable")),
        );
}

#[test]
fn yt_rss_reports_unparseable_output() {
    let home = TempDir::new().unwrap();

    lum_with_canned_ytdlp(&home, "not json\n")
        .args(["yt", "rss", RSS_TEST_VIDEO_URL])
        .assert()
        .failure()
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::contains("could not read channel_id"));
}

/// Live contract test against real yt-dlp + YouTube (ignored by default).
/// Pins the undocumented feed-URL conventions. Requires network + yt-dlp:
/// `cargo test -- --ignored yt_rss_live`.
#[test]
#[ignore]
fn yt_rss_live_resolves_both_feeds() {
    let expected = format!("{RSS_TEST_CHANNEL_FEED}{RSS_TEST_CHANNEL_FEED}");
    Command::cargo_bin("lum")
        .unwrap()
        .args(["yt", "rss", RSS_TEST_CHANNEL_URL, RSS_TEST_VIDEO_URL])
        .assert()
        .success()
        .stdout(expected);
}
