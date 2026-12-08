#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{fs, io::Write as _, path::PathBuf};

use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str::contains;
use tempfile::TempDir;

const HWDEC: &str = if cfg!(target_os = "macos") {
    "videotoolbox"
} else {
    "vaapi"
};

/// lum builds no helper for a Linux CPU other than x86-64.
const HAS_HELPER: bool = cfg!(any(target_os = "macos", target_arch = "x86_64"));

const HELPER: &str = if cfg!(target_os = "macos") {
    "scripts/uosc/bin/ziggy-darwin"
} else {
    "scripts/uosc/bin/ziggy-linux"
};

const UOSC_1: &[(&str, &str)] = &[
    ("src/uosc/main.lua", "-- uosc 1"),
    ("src/uosc/lib/old.lua", "-- old"),
    ("src/fonts/uosc_icons.otf", "icons 1"),
    ("src/fonts/uosc_textures.ttf", "textures 1"),
    ("README.md", "not for mpv"),
];

/// The next commit: one file changed, one gone, one new.
const UOSC_2: &[(&str, &str)] = &[
    ("src/uosc/main.lua", "-- uosc 2"),
    ("src/uosc/lib/new.lua", "-- new"),
    ("src/fonts/uosc_icons.otf", "icons 1"),
    ("src/fonts/uosc_textures.ttf", "textures 1"),
    ("README.md", "not for mpv"),
];

const THUMBFAST: &[(&str, &str)] = &[("thumbfast.lua", "-- thumbfast"), ("README.md", "readme")];

const GALLERY_VIEW: &[(&str, &str)] = &[
    ("scripts/playlist-view.lua", "-- playlist view"),
    ("scripts/gallery-thumbgen.lua", "-- thumbgen"),
    ("scripts/contact-sheet.lua", "-- not taken"),
    ("script-modules/gallery.lua", "-- gallery"),
];

const IMAGE_VIEWER: &[(&str, &str)] = &[
    ("scripts/status-line.lua", "-- status line"),
    ("scripts/minimap.lua", "-- not taken"),
];

/// The scripts whose upstream the tests do not change, with their archives.
const OTHER_SCRIPTS: [(&str, &[(&str, &str)]); 2] = [
    ("GALLERY_VIEW", GALLERY_VIEW),
    ("IMAGE_VIEWER", IMAGE_VIEWER),
];

fn mpv_dir(home: &TempDir) -> PathBuf {
    home.path().join("mpv")
}

fn upstream_file(home: &TempDir, name: &str) -> PathBuf {
    home.path().join("upstream").join(name)
}

/// lum that fetches nothing: each source is a file that does not exist, so a command that
/// goes to the network for it fails.
fn lum(home: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("MPV_HOME", mpv_dir(home))
        .env("LUM_MPV_TEST_ARCHIVE_UOSC", upstream_file(home, "missing"))
        .env(
            "LUM_MPV_TEST_ARCHIVE_THUMBFAST",
            upstream_file(home, "missing"),
        )
        .env("LUM_MPV_TEST_HELPER_UOSC", upstream_file(home, "missing"));
    for (name, _) in OTHER_SCRIPTS {
        cmd.env(
            format!("LUM_MPV_TEST_ARCHIVE_{name}"),
            upstream_file(home, "missing"),
        );
    }
    cmd
}

/// lum that fetches from the files `publish` wrote, in place of GitHub.
fn lum_upstream(home: &TempDir) -> Command {
    let mut cmd = lum(home);
    cmd.env(
        "LUM_MPV_TEST_ARCHIVE_UOSC",
        upstream_file(home, "uosc.tar.gz"),
    )
    .env(
        "LUM_MPV_TEST_ARCHIVE_THUMBFAST",
        upstream_file(home, "thumbfast.tar.gz"),
    )
    .env("LUM_MPV_TEST_HELPER_UOSC", upstream_file(home, "uosc.zip"));
    for (name, _) in OTHER_SCRIPTS {
        cmd.env(
            format!("LUM_MPV_TEST_ARCHIVE_{name}"),
            upstream_file(home, &format!("{name}.tar.gz")),
        );
    }
    cmd
}

/// A repository as GitHub archives it: everything in one folder named for the commit.
fn tar_gz(files: &[(&str, &str)]) -> Vec<u8> {
    let encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut builder = tar::Builder::new(encoder);
    for (path, text) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        builder
            .append_data(&mut header, format!("repo-0123abc/{path}"), text.as_bytes())
            .unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap()
}

/// The release zip of uosc, which holds the helper for both OSes.
fn helper_zip(text: &str) -> Vec<u8> {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for name in [
        "scripts/uosc/bin/ziggy-linux",
        "scripts/uosc/bin/ziggy-darwin",
    ] {
        zip.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn publish(home: &TempDir, uosc: &[(&str, &str)], thumbfast: &[(&str, &str)], helper: &str) {
    let dir = home.path().join("upstream");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("uosc.tar.gz"), tar_gz(uosc)).unwrap();
    fs::write(dir.join("thumbfast.tar.gz"), tar_gz(thumbfast)).unwrap();
    fs::write(dir.join("uosc.zip"), helper_zip(helper)).unwrap();
    for (name, files) in OTHER_SCRIPTS {
        fs::write(dir.join(format!("{name}.tar.gz")), tar_gz(files)).unwrap();
    }
}

/// A home with upstream at its first commits, and lum installed from it.
fn installed() -> TempDir {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");
    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .success();
    home
}

fn read(home: &TempDir, path: &str) -> String {
    fs::read_to_string(mpv_dir(home).join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn exists(home: &TempDir, path: &str) -> bool {
    mpv_dir(home).join(path).exists()
}

fn stdout(mut cmd: Command, args: &[&str]) -> String {
    let output = cmd.args(args).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn install_sets_up_scripts_fonts_helper_and_settings() {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");

    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .success()
        .stdout(contains("Installed uosc"))
        .stdout(contains("Installed thumbfast"))
        .stdout(contains("Installed gallery-view"))
        .stdout(contains("Installed image-viewer"))
        .stdout(contains("Set 23 settings"))
        .stdout(contains("Set 86 settings"))
        .stdout(contains("Set 1 setting in"))
        .stdout(contains("Set 5 settings"));

    assert_eq!(read(&home, "scripts/uosc/main.lua"), "-- uosc 1");
    assert_eq!(read(&home, "scripts/uosc/lib/old.lua"), "-- old");
    assert_eq!(read(&home, "fonts/uosc_icons.otf"), "icons 1");
    assert_eq!(read(&home, "fonts/uosc_textures.ttf"), "textures 1");
    assert_eq!(read(&home, "scripts/thumbfast.lua"), "-- thumbfast");
    assert_eq!(read(&home, "scripts/playlist-view.lua"), "-- playlist view");
    assert_eq!(read(&home, "script-modules/gallery.lua"), "-- gallery");
    for worker in 1..=4 {
        let path = format!("scripts/gallery-thumbgen-{worker}.lua");
        assert_eq!(read(&home, &path), "-- thumbgen", "one copy per worker");
    }
    assert!(!exists(&home, "scripts/gallery-thumbgen.lua"));
    assert_eq!(read(&home, "scripts/status-line.lua"), "-- status line");
    assert!(!exists(&home, "README.md"), "only what a script takes");
    assert!(!exists(&home, "scripts/contact-sheet.lua"));
    assert!(!exists(&home, "scripts/minimap.lua"));
    assert_eq!(exists(&home, HELPER), HAS_HELPER);
    #[cfg(unix)]
    if HAS_HELPER {
        use std::os::unix::fs::PermissionsExt as _;
        let mode = fs::metadata(mpv_dir(&home).join(HELPER))
            .unwrap()
            .permissions()
            .mode();
        assert_ne!(mode & 0o111, 0, "the helper must be executable");
    }

    let conf = read(&home, "mpv.conf");
    assert!(
        conf.starts_with(&format!(
            "border=no\n{}\n[image]\nprofile-cond=(function(v)",
            global_options()
        )),
        "{conf}"
    );
    for line in [
        "\nprofile-restore=copy\nscript-opts-add=status_line-enabled=yes,uosc-disable_elements=\"timeline,controls,volume,speed\"\n",
        "\n\n[image-bindings]\nprofile-cond=",
        "\ninput-commands=no-osd set user-data/lum/image 1; enable-section image allow-hide-cursor+allow-vo-dragging\n",
        "\n\n[non-image]\nprofile-cond=get('user-data/lum/image') == '1' and ",
        "\n\n[image-animation]\nprofile-cond=",
    ] {
        assert!(conf.contains(line), "{line} in {conf}");
    }
    assert!(conf.ends_with("\nloop-file=inf\n"), "{conf}");
    let input = read(&home, "input.conf");
    assert!(
        input.starts_with("MBTN_RIGHT script-binding uosc/menu\nmenu script-binding uosc/menu\n> script-binding uosc/next\n< script-binding uosc/prev\no script-binding uosc/open-file\np script-binding uosc/playlist\ns script-binding uosc/subtitles\na script-binding uosc/audio\ntab script-binding uosc/toggle-progress\nn {image} playlist-next\n"),
        "{input}"
    );
    for line in [
        "\nh {image} repeatable keypress LEFT\n",
        "\nMBTN_LEFT {image} ignore\n",
    ] {
        assert!(input.contains(line), "{line} in {input}");
    }
    assert!(
        input.ends_with("\nCtrl+p {image} frame-back-step\n"),
        "{input}"
    );
    assert_eq!(read(&home, "script-opts/uosc.conf"), "autoload=yes\n");
    assert_eq!(
        read(&home, "script-opts/playlist_view.conf"),
        "FLAG=m\nREMOVE=D\nRANDOM=\nmouse_support=no\nthumbnail_size=(ww * wh <= 1366 * 768) and {128, 128} or (ww * wh <= 1920 * 1200) and {192, 192} or {256, 256}\n"
    );
    assert_eq!(read(&home, "script-opts/status_line.conf"), "enabled=no\n");
    assert!(
        home.path().join("config/lum/mpv-state.json").exists(),
        "lum records what it installed"
    );
}

/// The options lum keeps before the first profile of `mpv.conf`, after the user's own.
fn global_options() -> String {
    format!(
        "osd-bar=no\nhwdec={HWDEC}\nkeepaspect-window=no\nvideo-sync=display-resample\nimage-display-duration=inf\nautocreate-playlist=same\nreset-on-next-file=video-zoom,panscan,video-align-x,video-align-y,video-rotate,vf\n"
    )
}

#[test]
fn installing_again_changes_nothing_and_needs_no_network() {
    let home = installed();
    let files = [
        "scripts/uosc/main.lua",
        "scripts/thumbfast.lua",
        "fonts/uosc_icons.otf",
        "mpv.conf",
        "input.conf",
    ];
    let modified = |home: &TempDir| -> Vec<_> {
        files
            .iter()
            .map(|file| {
                fs::metadata(mpv_dir(home).join(file))
                    .unwrap()
                    .modified()
                    .unwrap()
            })
            .collect()
    };
    let before = modified(&home);

    // The sources point at files that do not exist: any fetch would fail.
    lum(&home)
        .args(["mpv", "install"])
        .assert()
        .success()
        .stdout(contains("uosc: already installed"))
        .stdout(contains("thumbfast: already installed"))
        .stdout(contains("settings: in sync"));

    assert_eq!(modified(&home), before);
}

#[test]
fn settings_change_only_the_lines_lum_owns() {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");
    fs::create_dir_all(mpv_dir(&home)).unwrap();
    fs::write(
        mpv_dir(&home).join("mpv.conf"),
        "# my player\nborder=yes # frame\nvolume=70\n\n[slow]\nborder=no\nprofile-desc=slow machine\n",
    )
    .unwrap();
    fs::write(
        mpv_dir(&home).join("input.conf"),
        "# keys\ns screenshot\n> playlist-next\nx cycle pause\nh seek -5\n",
    )
    .unwrap();

    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .success();

    // Missing options go before the first profile, and lum's profiles after the user's.
    let conf = read(&home, "mpv.conf");
    assert!(
        conf.starts_with(&format!(
            "# my player\nborder=no\nvolume=70\n{}\n[slow]\nborder=no\nprofile-desc=slow machine\n\n[image]\nprofile-cond=",
            global_options()
        )),
        "{conf}"
    );
    // Image mode's h is not the user's h, which stays.
    let input = read(&home, "input.conf");
    assert!(
        input.starts_with("# keys\ns script-binding uosc/subtitles\n> script-binding uosc/next\nx cycle pause\nh seek -5\nMBTN_RIGHT script-binding uosc/menu\nmenu script-binding uosc/menu\n< script-binding uosc/prev\no script-binding uosc/open-file\np script-binding uosc/playlist\na script-binding uosc/audio\ntab script-binding uosc/toggle-progress\nn {image} playlist-next\n"),
        "{input}"
    );
    assert!(
        input.contains("\nh {image} repeatable keypress LEFT\n"),
        "{input}"
    );
}

#[test]
fn files_lum_did_not_install_are_replaced_only_with_force() {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");
    fs::create_dir_all(mpv_dir(&home).join("scripts/uosc")).unwrap();
    fs::write(mpv_dir(&home).join("scripts/uosc/main.lua"), "my own edit").unwrap();

    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("scripts/uosc/main.lua"))
        .stderr(contains("not installed by lum"))
        .stderr(contains("--force"));
    assert_eq!(read(&home, "scripts/uosc/main.lua"), "my own edit");
    assert!(
        !exists(&home, "fonts/uosc_icons.otf"),
        "nothing is half installed"
    );
    lum_upstream(&home)
        .args(["mpv", "status"])
        .assert()
        .success()
        .stdout(contains("uosc:").and(contains("unmanaged")));

    lum_upstream(&home)
        .args(["mpv", "install", "--force"])
        .assert()
        .success()
        .stdout(contains("Installed uosc"));
    assert_eq!(read(&home, "scripts/uosc/main.lua"), "-- uosc 1");
}

#[test]
fn files_already_the_same_as_upstream_are_taken_over_without_force() {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");
    fs::create_dir_all(mpv_dir(&home).join("scripts")).unwrap();
    fs::write(mpv_dir(&home).join("scripts/thumbfast.lua"), "-- thumbfast").unwrap();

    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .success()
        .stdout(contains("Installed thumbfast"));
    lum_upstream(&home)
        .args(["mpv", "status"])
        .assert()
        .success()
        .stdout(contains("thumbfast:").and(contains("installed")));
}

#[test]
fn update_replaces_changed_files_and_removes_the_ones_upstream_dropped() {
    let home = installed();
    fs::write(mpv_dir(&home).join("scripts/uosc/mine.lua"), "-- mine").unwrap();
    fs::write(mpv_dir(&home).join("scripts/other.lua"), "-- other").unwrap();
    publish(&home, UOSC_2, THUMBFAST, "helper 1");

    lum_upstream(&home)
        .args(["mpv", "update"])
        .assert()
        .success()
        .stdout(contains("Updated uosc"))
        .stdout(contains("thumbfast: up to date"))
        .stdout(contains("settings: in sync"));

    assert_eq!(read(&home, "scripts/uosc/main.lua"), "-- uosc 2");
    assert_eq!(read(&home, "scripts/uosc/lib/new.lua"), "-- new");
    assert!(!exists(&home, "scripts/uosc/lib/old.lua"));
    assert_eq!(read(&home, "scripts/uosc/mine.lua"), "-- mine");
    assert_eq!(read(&home, "scripts/other.lua"), "-- other");
    assert_eq!(exists(&home, HELPER), HAS_HELPER, "the helper stays");

    lum_upstream(&home)
        .args(["mpv", "update"])
        .assert()
        .success()
        .stdout(contains("uosc: up to date"))
        .stdout(contains("thumbfast: up to date"));
}

#[test]
fn update_takes_a_new_helper_release() {
    if !HAS_HELPER {
        return;
    }
    let home = installed();
    publish(&home, UOSC_1, THUMBFAST, "helper 2");

    lum_upstream(&home)
        .args(["mpv", "update"])
        .assert()
        .success()
        .stdout(contains("Updated uosc helper"))
        .stdout(contains("uosc: up to date").not());
    assert_eq!(read(&home, HELPER), "helper 2");
}

#[test]
fn update_needs_something_installed_by_lum() {
    let home = TempDir::new().unwrap();
    lum(&home)
        .args(["mpv", "update"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("lum mpv install"));
}

#[test]
fn a_dry_run_changes_nothing() {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");

    lum_upstream(&home)
        .args(["mpv", "install", "--dry-run"])
        .assert()
        .success()
        .stdout(contains("uosc: would install"))
        .stdout(contains("thumbfast: would install"))
        .stdout(contains("mpv.conf: would set 23 settings"))
        .stdout(contains("border: (unset) -> no"));
    assert!(!mpv_dir(&home).exists(), "no folder, no file");
    assert!(!home.path().join("config/lum/mpv-state.json").exists());

    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .success();
    publish(&home, UOSC_2, THUMBFAST, "helper 1");
    lum_upstream(&home)
        .args(["mpv", "update", "--dry-run"])
        .assert()
        .success()
        .stdout(contains("uosc: would update"));
    assert_eq!(read(&home, "scripts/uosc/main.lua"), "-- uosc 1");
    assert!(exists(&home, "scripts/uosc/lib/old.lua"));
    // Nothing is left behind in the folder either.
    let names: Vec<_> = fs::read_dir(mpv_dir(&home))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(
        names.iter().all(|name| !name.starts_with(".lum")),
        "{names:?}"
    );
}

#[test]
fn a_dry_run_that_would_fail_says_so() {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");
    fs::create_dir_all(mpv_dir(&home).join("scripts/uosc")).unwrap();
    fs::write(mpv_dir(&home).join("scripts/uosc/main.lua"), "mine").unwrap();

    lum_upstream(&home)
        .args(["mpv", "install", "--dry-run"])
        .assert()
        .failure()
        .stderr(contains("--force"));
    assert_eq!(read(&home, "scripts/uosc/main.lua"), "mine");
}

#[test]
fn files_that_went_missing_come_back_with_install() {
    let home = installed();
    fs::remove_file(mpv_dir(&home).join("scripts/thumbfast.lua")).unwrap();

    lum_upstream(&home)
        .args(["mpv", "status"])
        .assert()
        .success()
        .stdout(contains("thumbfast:").and(contains("missing")))
        .stdout(contains("lum mpv install"));
    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .success()
        .stdout(contains("uosc: already installed"))
        .stdout(contains("Restored thumbfast"));
    assert_eq!(read(&home, "scripts/thumbfast.lua"), "-- thumbfast");
}

#[test]
fn status_tells_what_is_installed_current_and_drifted() {
    let home = TempDir::new().unwrap();
    publish(&home, UOSC_1, THUMBFAST, "helper 1");
    let report = stdout(lum_upstream(&home), &["mpv", "status"]);
    assert!(report.contains(&format!("Config folder:     {}", mpv_dir(&home).display())));
    assert!(
        report.contains("uosc:              not installed, newest "),
        "{report}"
    );
    assert!(
        report.contains("mpv.conf:          23 to apply"),
        "{report}"
    );
    assert!(report.contains("  border: (unset) -> no"), "{report}");
    assert!(
        report.contains("  [image] h: (unset) -> repeatable keypress LEFT"),
        "{report}"
    );
    assert!(report.contains("lum mpv install"), "{report}");

    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .success();
    let report = stdout(lum_upstream(&home), &["mpv", "status"]);
    assert!(
        report.contains("uosc:              installed ("),
        "{report}"
    );
    assert!(report.contains("), up to date"), "{report}");
    assert!(report.contains("mpv.conf:          in sync"), "{report}");
    assert!(!report.contains("Run "), "{report}");

    publish(&home, UOSC_2, THUMBFAST, "helper 1");
    fs::write(mpv_dir(&home).join("mpv.conf"), "border=yes\n").unwrap();
    let report = stdout(lum_upstream(&home), &["mpv", "status"]);
    assert!(
        report.contains("uosc:              installed ("),
        "{report}"
    );
    assert!(report.contains("), newest "), "{report}");
    assert!(
        report.contains("thumbfast:         installed ("),
        "{report}"
    );
    assert!(
        report.contains("mpv.conf:          23 to apply"),
        "{report}"
    );
    assert!(report.contains("  border: yes -> no"), "{report}");
}

#[test]
fn status_without_the_network_says_the_newest_is_unknown() {
    let home = installed();
    lum(&home)
        .args(["mpv", "status"])
        .assert()
        .success()
        .stdout(contains("newest unknown ("));
}

#[test]
fn uninstall_removes_what_lum_installed_and_nothing_else() {
    let home = installed();
    fs::write(mpv_dir(&home).join("scripts/mine.lua"), "-- mine").unwrap();

    lum(&home)
        .args(["mpv", "uninstall"])
        .assert()
        .success()
        .stdout(contains("Removed uosc"))
        .stdout(contains("Removed thumbfast"))
        .stdout(contains("Removed gallery-view"));

    assert!(
        !exists(&home, "scripts/uosc"),
        "its folder goes with its files"
    );
    assert!(!exists(&home, "scripts/thumbfast.lua"));
    assert!(!exists(&home, "scripts/gallery-thumbgen-4.lua"));
    assert!(!exists(&home, "fonts"), "an emptied folder goes too");
    assert!(!exists(&home, "script-modules"));
    assert_eq!(read(&home, "scripts/mine.lua"), "-- mine");
    assert!(read(&home, "mpv.conf").contains("border=no"));
    assert!(read(&home, "input.conf").contains("uosc/menu"));

    lum(&home)
        .args(["mpv", "uninstall"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("has not installed anything"));
}

#[test]
fn what_lum_installed_in_one_folder_says_nothing_about_another() {
    let home = installed();
    let other = home.path().join("other");
    fs::create_dir_all(other.join("scripts")).unwrap();
    fs::write(other.join("scripts/thumbfast.lua"), "-- not lum's").unwrap();

    lum(&home)
        .env("MPV_HOME", &other)
        .args(["mpv", "uninstall"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("has not installed anything in"));
    assert_eq!(
        fs::read_to_string(other.join("scripts/thumbfast.lua")).unwrap(),
        "-- not lum's"
    );
    lum_upstream(&home)
        .env("MPV_HOME", &other)
        .args(["mpv", "status"])
        .assert()
        .success()
        .stdout(contains("thumbfast:").and(contains("unmanaged")));
    // The record of the first folder is still there.
    assert_eq!(read(&home, "scripts/thumbfast.lua"), "-- thumbfast");
    lum(&home)
        .args(["mpv", "install"])
        .assert()
        .success()
        .stdout(contains("already installed"));
}

#[test]
fn an_archive_missing_what_a_script_takes_installs_nothing() {
    let home = TempDir::new().unwrap();
    let moved: Vec<_> = UOSC_1
        .iter()
        .filter(|(path, _)| *path != "src/fonts/uosc_icons.otf")
        .copied()
        .collect();
    publish(&home, &moved, THUMBFAST, "helper 1");

    lum_upstream(&home)
        .args(["mpv", "install"])
        .assert()
        .failure()
        .code(1)
        .stderr(contains("src/fonts/uosc_icons.otf").and(contains("moved")));
    assert!(!exists(&home, "scripts"), "nothing is half installed");
    assert!(!home.path().join("config/lum/mpv-state.json").exists());
}

#[test]
fn config_path_is_mpv_home_or_mpv_in_the_xdg_config_folder() {
    let home = TempDir::new().unwrap();
    lum(&home)
        .args(["mpv", "config-path"])
        .assert()
        .success()
        .stdout(format!("{}\n", mpv_dir(&home).display()));
    lum(&home)
        .env_remove("MPV_HOME")
        .args(["mpv", "config-path"])
        .assert()
        .success()
        .stdout(format!("{}\n", home.path().join("config/mpv").display()));
}

#[test]
fn a_bare_group_prints_help_and_exits_2() {
    Command::cargo_bin("lum")
        .unwrap()
        .arg("mpv")
        .assert()
        .failure()
        .code(2)
        .stderr(contains("install").and(contains("update")));
}
