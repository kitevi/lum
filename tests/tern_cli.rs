// Not on Windows, where nothing moves the user's font folder, which an install writes to.
#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    fs,
    os::unix::fs::symlink,
    path::{Path, PathBuf},
    time::Duration,
};

use assert_cmd::Command;
use predicates::prelude::*;
use predicates::str::{contains, is_match};
use serde_json::{Value, json};
use tempfile::TempDir;

const THEME: &str = "themes/github-light-colorblind.css";
const PLUGIN: &str = "plugins/ssh-colors/window.luau";

/// lum with everything in `home`. The font's download is a file that does not exist, and
/// TERN_PANE is unset, since the tests may run in a Tern window, which is not theirs to reload.
fn lum(home: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("TERN_CONFIG_DIR", home.path().join("tern"))
        .env(
            "LUM_FONT_TEST_ARTIFACT_DMCA_SANS_SERIF",
            home.path().join("missing.zip"),
        )
        .env_remove("TERN_PANE")
        .arg("tern");
    cmd
}

/// lum in a Tern window. `sh` stands in for tern: `sh ctl …` runs this file.
fn lum_in_window(home: &TempDir, ctl: &str) -> Command {
    fs::write(home.path().join("ctl"), ctl).unwrap();
    let mut cmd = lum(home);
    cmd.current_dir(home.path())
        .env("TERN_PANE", "1")
        .env("TERN_EXE", "/bin/sh");
    cmd
}

/// A home with the font in place.
fn home() -> TempDir {
    let home = TempDir::new().unwrap();
    fs::create_dir_all(font_dir(&home)).unwrap();
    home
}

fn font_dir(home: &TempDir) -> PathBuf {
    home.path().join(if cfg!(target_os = "macos") {
        "Library/Fonts/dmca-sans-serif"
    } else {
        "data/fonts/dmca-sans-serif"
    })
}

fn in_tern(home: &TempDir, path: impl AsRef<Path>) -> PathBuf {
    home.path().join("tern").join(path)
}

fn put(home: &TempDir, path: &str, text: &str) {
    let file = in_tern(home, path);
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

fn read(home: &TempDir, path: impl AsRef<Path>) -> String {
    let file = in_tern(home, path);
    fs::read_to_string(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()))
}

fn settings(home: &TempDir) -> Value {
    serde_json::from_str(&read(home, "settings.json")).unwrap()
}

/// What an install puts in Tern's folder: the files of `src/tern/config`, by their path.
fn lums_files() -> Vec<(PathBuf, String)> {
    let config = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tern/config");
    ignore::Walk::new(&config)
        .map(|entry| entry.unwrap().into_path())
        .filter(|file| file.is_file() && !file.ends_with("settings.json"))
        .map(|file| {
            let path = file.strip_prefix(&config).unwrap().to_owned();
            (path, fs::read_to_string(file).unwrap())
        })
        .collect()
}

/// Its settings, without the ones it keeps at Tern's default.
fn lums_settings() -> Value {
    let mut settings: Value =
        serde_json::from_str(include_str!("../src/tern/config/settings.json")).unwrap();
    settings
        .as_object_mut()
        .unwrap()
        .retain(|_, value| !value.is_null());
    settings
}

fn assert_installed(home: &TempDir) {
    for (path, text) in lums_files() {
        assert_eq!(read(home, &path), text, "{}", path.display());
    }
    lum(home)
        .arg("status")
        .assert()
        .success()
        .stdout(contains("settings.json:     in sync"))
        .stdout(contains("Run `lum").not());
}

#[test]
fn install_puts_everything_in_place_and_then_changes_nothing() {
    let home = home();
    lum(&home)
        .arg("status")
        .assert()
        .success()
        .stdout(contains("ssh-colors:        not installed"))
        .stdout(contains("Run `lum tern install`"));

    lum(&home)
        .arg("install")
        .assert()
        .success()
        .stdout(contains("✓ Installed theme"))
        .stdout(contains("✓ Set 24 settings in"))
        .stdout(contains("dmca-sans-serif: already installed"))
        .stdout(contains("run `tern restart`"));
    assert_installed(&home);
    assert_eq!(settings(&home), lums_settings());

    let written = || {
        let files = lums_files().into_iter().map(|(path, _)| path);
        files
            .chain([PathBuf::from("settings.json")])
            .map(|path| fs::metadata(in_tern(&home, path)).unwrap().modified())
            .map(Result::unwrap)
            .collect::<Vec<_>>()
    };
    let before = written();
    lum(&home)
        .arg("install")
        .assert()
        .success()
        .stdout(contains("settings: in sync"))
        .stdout(contains("✓").not())
        .stdout(contains("tern restart").not());
    assert_eq!(written(), before);
}

#[test]
fn install_puts_back_what_differs() {
    let home = home();
    lum(&home).arg("install").assert().success();

    put(&home, THEME, "/* another */");
    put(&home, PLUGIN, "-- another");
    fs::remove_file(in_tern(&home, "plugins/always-a-tab/window.luau")).unwrap();
    let changed = read(&home, "settings.json").replace("\"Solid\"", "\"Clear\"");
    put(&home, "settings.json", &changed);
    lum(&home)
        .arg("status")
        .assert()
        .success()
        .stdout(contains("outdated").count(3))
        .stdout(contains("settings.json:     1 to apply"))
        .stdout(contains(r#"material: "Clear" -> "Solid""#))
        .stdout(contains("Run `lum tern install`"));

    lum(&home)
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(contains("ssh-colors: would update"));
    assert_eq!(read(&home, PLUGIN), "-- another");
    assert_eq!(read(&home, "settings.json"), changed);

    lum(&home)
        .arg("install")
        .assert()
        .success()
        .stdout(contains("✓ Updated").count(3))
        .stdout(contains("✓ Set 1 setting in"));
    assert_installed(&home);
}

#[test]
fn install_keeps_what_lum_does_not_have_and_status_names_it() {
    let home = home();
    put(&home, "plugins/mine/plugin.toml", "schema = 1");
    put(
        &home,
        "settings.json",
        r#"{"zoom": 1.25, "theme": "Dark", "keymap": "ghostty", "agents": {"custom": [{"env": {"KEY": "secret"}}]}}"#,
    );

    let only_here = is_match("Only here: +agents.custom, plugins/mine, zoom\n").unwrap();
    lum(&home)
        .arg("status")
        .assert()
        .success()
        .stdout(contains(r#"theme: "Dark" -> "Light""#))
        .stdout(contains(r#"keymap: "ghostty" -> (unset)"#))
        .stdout(only_here.clone())
        .stdout(contains("secret").not());
    lum(&home).arg("install").assert().success();
    lum(&home)
        .arg("status")
        .assert()
        .success()
        .stdout(contains("settings.json:     in sync"))
        .stdout(only_here);

    let mut expected = lums_settings();
    expected["zoom"] = json!(1.25);
    expected["agents"]["custom"] = json!([{"env": {"KEY": "secret"}}]);
    assert_eq!(settings(&home), expected);
    assert_eq!(read(&home, "plugins/mine/plugin.toml"), "schema = 1");
}

#[test]
fn a_dry_run_writes_nothing() {
    let home = TempDir::new().unwrap();

    lum(&home)
        .args(["install", "--dry-run"])
        .assert()
        .success()
        .stdout(contains("theme: would install"))
        .stdout(contains("dmca-sans-serif: would install"))
        .stdout(contains("settings: would set"))
        .stdout(contains(r#"theme: (unset) -> "Light""#))
        .stdout(contains("tern restart").not());
    assert!(!in_tern(&home, "").exists());
    assert!(!font_dir(&home).exists());
}

#[test]
fn uninstall_takes_out_what_lum_has_and_nothing_else() {
    let home = home();
    let mine = json!({"zoom": 1.25, "agents": {"custom": []}});
    put(&home, "settings.json", &mine.to_string());
    put(&home, "plugins/mine/plugin.toml", "schema = 1");
    lum(&home).arg("install").assert().success();
    put(&home, THEME, "/* another */");

    lum(&home)
        .arg("uninstall")
        .assert()
        .success()
        .stdout(contains("✓ Removed theme"))
        .stdout(contains("✓ Removed ssh-colors"))
        .stdout(contains("run `tern restart`"));
    assert_eq!(settings(&home), mine);
    assert!(!in_tern(&home, THEME).exists());
    assert!(!in_tern(&home, "plugins/ssh-colors").exists());
    assert_eq!(read(&home, "plugins/mine/plugin.toml"), "schema = 1");
    assert!(font_dir(&home).exists());

    lum(&home)
        .arg("uninstall")
        .assert()
        .failure()
        .stderr(contains("nothing of lum's"));
}

#[test]
fn a_linked_folder_loses_the_link_and_keeps_its_files() {
    for (command, says) in [
        ("install", "✓ Updated ssh-colors"),
        ("uninstall", "✓ Removed ssh-colors"),
    ] {
        let home = home();
        let (plugin, checkout) = (
            in_tern(&home, "plugins/ssh-colors"),
            home.path().join("src"),
        );
        put(&home, PLUGIN, "-- mine");
        fs::rename(&plugin, &checkout).unwrap();
        symlink(&checkout, &plugin).unwrap();

        lum(&home)
            .arg(command)
            .assert()
            .success()
            .stdout(contains(says));
        assert!(!plugin.is_symlink());
        let kept = fs::read_to_string(checkout.join("window.luau")).unwrap();
        assert_eq!(kept, "-- mine");
    }
}

#[test]
fn damaged_settings_are_set_aside() {
    for text in ["{\"theme\":", "[]"] {
        let home = home();
        put(&home, "settings.json", text);

        lum(&home)
            .arg("install")
            .assert()
            .success()
            .stdout(contains("settings.json.damaged"));
        assert_eq!(settings(&home), lums_settings());
        assert_eq!(read(&home, "settings.json.damaged"), text);
    }
}

#[test]
fn a_font_that_does_not_install_stops_nothing() {
    let home = TempDir::new().unwrap();

    lum(&home)
        .arg("install")
        .assert()
        .success()
        // The font comes last: Tern may save a setting while it downloads.
        .stdout(is_match("(?s)✓ Set 24 settings.*Note: Tern will use another font").unwrap());
    lum(&home)
        .arg("status")
        .assert()
        .success()
        .stdout(contains("dmca-sans-serif:   not installed"))
        .stdout(contains("Run `lum tern install`"));
}

#[test]
fn a_new_font_needs_a_restart_of_tern() {
    let home = TempDir::new().unwrap();
    let zip = home.path().join("font.zip");
    let mut writer = zip::ZipWriter::new(fs::File::create(&zip).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    writer.start_file("Font.ttf", options).unwrap();
    writer.finish().unwrap();

    lum_in_window(&home, "exit 0")
        .arg("install")
        .env("LUM_FONT_TEST_ARTIFACT_DMCA_SANS_SERIF", zip)
        .assert()
        .success()
        .stdout(is_match("(?s)✓ Installed dmca-sans-serif.*run `tern restart`").unwrap());
}

#[test]
fn open_windows_take_the_settings_over() {
    let home = home();
    let steps = r#"[ "$1" = --file ] && cat "$2" > steps"#;
    // The second time too: a window may still have the settings from before the first.
    for (command, says, material) in [
        ("install", "✓ Set 24 settings", "solid"),
        ("install", "settings: in sync", "solid"),
        ("uninstall", "✓ Removed 24 settings", "clear"),
    ] {
        lum_in_window(&home, steps)
            .arg(command)
            .assert()
            .success()
            .stdout(contains(says))
            .stdout(contains("✓ Reloaded the settings of every Tern window"))
            .stdout(contains("tern restart").not());
        let steps = home.path().join("steps");
        assert_eq!(
            fs::read_to_string(&steps).unwrap(),
            format!("plugins run reload_config\nstyle {material}\n")
        );
        fs::remove_file(steps).unwrap();
    }

    lum_in_window(&home, "exit 1")
        .arg("install")
        .assert()
        .success()
        .stdout(contains("✓ Reloaded").not())
        .stdout(contains("run `tern restart`"));
}

#[test]
fn a_window_out_of_sight_does_not_hold_lum_up() {
    let home = home();
    lum_in_window(&home, "exec sleep 60")
        .arg("install")
        .timeout(Duration::from_secs(30))
        .assert()
        .success()
        .stdout(contains("✓ Reloaded the settings of every Tern window"));
}

#[test]
fn config_path_is_where_tern_looks() {
    let home = TempDir::new().unwrap();
    let default = home.path().join(if cfg!(target_os = "macos") {
        "Library/Application Support/Tern"
    } else {
        "config/tern"
    });

    lum(&home)
        .arg("config-path")
        .assert()
        .success()
        .stdout(format!("{}\n", home.path().join("tern").display()));
    lum(&home)
        .arg("config-path")
        .env_remove("TERN_CONFIG_DIR")
        .assert()
        .success()
        .stdout(format!("{}\n", default.display()));
}
