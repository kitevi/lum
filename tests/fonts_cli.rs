use std::{
    io::Write,
    path::{Path, PathBuf},
};

use assert_cmd::{Command, assert::Assert};
use predicates::str::contains;
use tempfile::TempDir;
use zip::write::SimpleFileOptions;

/// Run lum, which takes the font from `archive` instead of GitHub.
fn lum(home: &TempDir, archive: &Path, args: &[&str]) -> Assert {
    Command::cargo_bin("lum")
        .unwrap()
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("LUM_FONT_TEST_ARTIFACT_DMCA_SANS_SERIF", archive)
        .args(args)
        .assert()
}

fn font_dir(home: &TempDir) -> PathBuf {
    let fonts = if cfg!(target_os = "macos") {
        "Library/Fonts"
    } else {
        "data/fonts"
    };
    home.path().join(fonts).join("dmca-sans-serif")
}

/// Create a minimal zip containing fake TTF files for testing.
fn create_test_font_zip(home: &TempDir) -> PathBuf {
    let zip_path = home.path().join("test-font.zip");
    let file = std::fs::File::create(&zip_path).unwrap();
    let mut writer = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default();

    writer.start_file("FakeFont-Regular.ttf", options).unwrap();
    writer.write_all(b"fake-ttf-content").unwrap();

    writer
        .start_file("subdir/FakeFont-Bold.ttf", options)
        .unwrap();
    writer.write_all(b"fake-ttf-bold").unwrap();

    // DMCA upstream includes compatibility aliases that must not be installed,
    // otherwise they shadow real Windows Arial/Tahoma in fontconfig.
    writer.start_file("Arial.ttf", options).unwrap();
    writer.write_all(b"fake-dmca-Arial-alias").unwrap();

    writer.start_file("Tahoma.ttf", options).unwrap();
    writer.write_all(b"fake-dmca-Tahoma-alias").unwrap();

    // Include a non-TTF file that should be skipped
    writer.start_file("readme.txt", options).unwrap();
    writer.write_all(b"not a font").unwrap();

    writer.finish().unwrap();
    zip_path
}

#[test]
fn font_status_shows_the_path_and_whether_it_is_installed() {
    let home = TempDir::new().unwrap();
    let font_dir = font_dir(&home);
    let status = |state: &str| {
        let path = font_dir.display();
        lum(
            &home,
            Path::new(""),
            &["packages", "status", "dmca-sans-serif"],
        )
        .success()
        .stdout(format!(
            "State:             {state}\nPath:              {path}\n"
        ));
    };
    status("not installed");
    std::fs::create_dir_all(&font_dir).unwrap();
    status("installed");
}

#[test]
fn font_install_extracts_ttf_files() {
    let home = TempDir::new().unwrap();
    let archive = create_test_font_zip(&home);
    let font_dir = font_dir(&home);
    let path = font_dir.display();

    lum(
        &home,
        &archive,
        &["packages", "install", "dmca-sans-serif", "--dry-run"],
    )
    .success()
    .stdout(format!(
        "\u{2022} dmca-sans-serif: would install in {path}\n"
    ));
    assert!(!font_dir.exists());

    lum(&home, &archive, &["packages", "install", "dmca-sans-serif"])
        .success()
        .stdout(contains(format!(
            "\u{2713} dmca-sans-serif: installed in {path}\n"
        )));
    assert!(font_dir.join("FakeFont-Regular.ttf").exists());
    assert!(font_dir.join("FakeFont-Bold.ttf").exists());
    assert!(!font_dir.join("Arial.ttf").exists());
    assert!(!font_dir.join("Tahoma.ttf").exists());
    assert!(!font_dir.join("readme.txt").exists());
    assert!(!font_dir.join("subdir").exists());
}

#[test]
fn font_is_only_replaced_by_force_and_never_by_a_bad_archive() {
    let home = TempDir::new().unwrap();
    let archive = create_test_font_zip(&home);
    let bad = home.path().join("bad-font.zip");
    std::fs::write(&bad, "not a zip").unwrap();
    let regular = font_dir(&home).join("FakeFont-Regular.ttf");
    let force = ["packages", "install", "dmca-sans-serif", "--force"];

    lum(&home, &bad, &["packages", "install", "dmca-sans-serif"]).failure();
    assert!(!font_dir(&home).exists());

    lum(&home, &archive, &["packages", "install", "dmca-sans-serif"]).success();
    std::fs::write(&regular, "old").unwrap();
    for command in ["install", "update"] {
        lum(&home, &bad, &["packages", command, "dmca-sans-serif"])
            .success()
            .stdout("\u{2022} dmca-sans-serif: up to date\n");
    }
    lum(&home, &bad, &force).failure();
    assert_eq!(std::fs::read_to_string(&regular).unwrap(), "old");

    lum(&home, &archive, &force).success();
    let text = std::fs::read_to_string(&regular).unwrap();
    assert_eq!(text, "fake-ttf-content");
}

#[test]
fn font_uninstall_removes_font_directory() {
    let home = TempDir::new().unwrap();
    let archive = create_test_font_zip(&home);
    let uninstall = || {
        lum(
            &home,
            &archive,
            &["packages", "uninstall", "dmca-sans-serif"],
        )
    };
    uninstall()
        .code(1)
        .stderr(contains("dmca-sans-serif: lum has not installed it"));

    lum(&home, &archive, &["packages", "install", "dmca-sans-serif"]).success();
    uninstall().success().stdout(contains(format!(
        "\u{2713} dmca-sans-serif: deleted {}",
        font_dir(&home).display()
    )));
    assert!(!font_dir(&home).exists());
}
