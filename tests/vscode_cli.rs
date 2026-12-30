// lum's VS Code extensions, with a stand-in for VS Code's `code`.
#![cfg(unix)]

mod common;

use std::{fs, io};

use assert_cmd::Command;
use common::Home;
use predicates::str::contains;

/// Lists the extensions in `list`, and keeps the package it is given.
const CODE: &str = r#"case "$1" in
  --list-extensions) cat "$HOME/list" ;;
  --install-extension) cp "$2" "$HOME/installed.vsix" ;;
esac"#;

/// A file of the package that `code` was given.
fn packaged(home: &Home, path: &str) -> String {
    let vsix = fs::File::open(home.path("installed.vsix")).unwrap();
    let mut vsix = zip::ZipArchive::new(vsix).unwrap();
    let file = vsix.by_name(&format!("extension/{path}")).unwrap();
    io::read_to_string(file).unwrap()
}

/// lum with an isolated state dir and local upstream fixtures for blood.
fn lum_blood(home: &Home) -> Command {
    let mut lum = Command::cargo_bin("lum").unwrap();
    lum.env_clear()
        .env("HOME", home.path(""))
        .env("PATH", home.path("bin"))
        .env("HOMEBREW_PREFIX", home.path("brew"))
        .env("LUM_K1_ROOT", home.path("k1"))
        .env("XDG_STATE_HOME", home.path("state"))
        .env("ALL_PROXY", "http://127.0.0.1:1")
        .env("LUM_VSCODE_TEST_BLOOD_RELEASE", home.path("release.json"))
        .env(
            "LUM_VSCODE_TEST_BLOOD_ARCHIVE",
            home.path("upstream.tar.gz"),
        );
    lum
}

fn write_blood_upstream(home: &Home, tag: &str, grammar_marker: &str, readme: &str) {
    home.put(
        "release.json",
        &serde_json::json!({
            "tag_name": tag,
            "published_at": "2026-12-30T09:29:24Z",
        })
        .to_string(),
    );
    let archive = fs::File::create(home.path("upstream.tar.gz")).unwrap();
    let encoder = flate2::write::GzEncoder::new(archive, flate2::Compression::default());
    let mut builder = tar::Builder::new(encoder);
    let manifest = include_str!("../src/vscode/blood/package.json");
    let grammar = format!(r#"{{"name":"Blood","marker":"{grammar_marker}"}}"#);
    for (name, text) in [
        ("package.json", manifest),
        ("blood.tmLanguage.json", grammar.as_str()),
        (
            "language-configuration.json",
            include_str!("../src/vscode/blood/language-configuration.json"),
        ),
        ("README.md", readme),
        ("LICENSE", "MIT license"),
    ] {
        let path = format!("blood-src/editors/textmate/{name}");
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        builder
            .append_data(&mut header, path, text.as_bytes())
            .unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap();
}

fn cache_path(home: &Home) -> std::path::PathBuf {
    home.path("state/lum/vscode-blood.json")
}

fn edit_cache(home: &Home, edit: impl FnOnce(&mut serde_json::Value)) {
    let path = cache_path(home);
    let mut value: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut value);
    fs::write(&path, serde_json::to_string_pretty(&value).unwrap()).unwrap();
}

fn blood_state(home: &Home) -> String {
    let output = lum_blood(home).args(["vscode", "list"]).output().unwrap();
    assert!(output.status.success());
    let list = String::from_utf8(output.stdout).unwrap();
    list.lines()
        .find(|line| line.starts_with("blood "))
        .unwrap()
        .split_whitespace()
        .collect::<Vec<_>>()[2]
        .to_owned()
}
#[test]
fn vs_code_gets_ctagapult_once() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    home.lum(&["vscode", "install", "ctagapult", "--dry-run"])
        .success()
        .stdout("• ctagapult: would install\n");
    assert!(!home.path("installed.vsix").exists());
    home.lum(&["vscode", "install", "ctagapult"])
        .success()
        .stdout("✓ ctagapult: installed\n");

    let manifest: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    for file in ["main", "icon"] {
        let path = manifest[file].as_str().unwrap().trim_start_matches("./");
        assert!(!packaged(&home, path).is_empty());
    }
    assert!(!packaged(&home, "README.md").is_empty());
    assert!(
        manifest["categories"]
            .as_array()
            .is_some_and(|it| !it.is_empty())
    );
    assert!(
        manifest["keywords"]
            .as_array()
            .is_some_and(|it| !it.is_empty())
    );
    assert!(manifest["repository"]["url"].is_string());
    let version = manifest["version"].as_str().unwrap();
    assert!(version.starts_with("1.0.0+sha"), "{version}");

    fs::remove_file(home.path("installed.vsix")).unwrap();
    home.put("list", &format!("kitevi.ctagapult@{version}\n"));
    home.lum(&["vscode", "install", "ctagapult"])
        .success()
        .stdout("• ctagapult: up to date\n");
    assert!(!home.path("installed.vsix").exists());
    assert!(
        home.listed("vscode", "ctagapult")
            .starts_with("ctagapult extension installed ")
    );

    home.put("list", "kitevi.ctagapult@1.0.0+sha00000000\n");
    assert!(
        home.listed("vscode", "ctagapult")
            .starts_with("ctagapult extension outdated ")
    );
    home.lum(&["vscode", "update", "ctagapult"])
        .success()
        .stdout(contains(
            "✓ ctagapult: updated\n  Open VS Code windows keep the old one",
        ));
}

#[test]
fn vs_code_gets_blood_syntax_highlighting() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    home.lum(&["vscode", "install", "blood"])
        .success()
        .stdout("✓ blood: installed\n");

    let manifest: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    assert_eq!(manifest["publisher"], "anomalyco");
    assert_eq!(manifest["name"], "blood");
    assert_eq!(manifest["icon"], "icon.svg");
    assert_eq!(manifest["contributes"]["grammars"][0]["language"], "blood");
    let version = manifest["version"].as_str().unwrap();
    assert!(version.starts_with("0.0.0+blood.sha"), "{version}");
    for file in [
        "icon.svg",
        "blood.tmLanguage.json",
        "language-configuration.json",
        "LICENSE",
        "README.md",
    ] {
        assert!(!packaged(&home, file).is_empty(), "{file}");
    }

    home.put("list", &format!("anomalyco.blood@{version}\n"));
    home.lum(&["vscode", "install", "blood"])
        .success()
        .stdout("• blood: up to date\n");
    assert!(
        home.listed("vscode", "blood")
            .starts_with("blood extension installed ")
    );
}

#[test]
fn install_without_names_gives_every_extension() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "");
    home.lum(&["vscode", "install", "--dry-run"])
        .success()
        .stdout("• blood: would install\n• ctagapult: would install\n");
    home.lum(&["vscode", "install"])
        .success()
        .stdout("✓ blood: installed\n✓ ctagapult: installed\n");
}

#[test]
fn vs_code_is_told_to_uninstall_the_extension() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    for command in ["update", "uninstall"] {
        home.lum(&["vscode", command, "ctagapult"])
            .code(1)
            .stderr(contains("ctagapult: lum has not installed it"));
    }
    home.put("list", "kitevi.ctagapult@1.0.1\n");
    home.calls();
    home.lum(&["vscode", "uninstall", "ctagapult"])
        .success()
        .stdout("✓ ctagapult: uninstalled\n");
    assert_eq!(
        home.calls()[1..],
        ["code --uninstall-extension kitevi.ctagapult"]
    );
}

#[test]
fn without_vs_code_there_is_nothing_to_give_it_to() {
    let home = Home::new();
    assert!(
        home.listed("vscode", "ctagapult")
            .starts_with("ctagapult extension unavailable ")
    );
    assert!(
        home.listed("vscode", "blood")
            .starts_with("blood extension unavailable ")
    );
    home.lum(&["vscode", "install", "ctagapult"])
        .code(1)
        .stderr(contains("ctagapult: VS Code's `code` is not on PATH"));
}

#[test]
fn blood_tracks_upstream_releases_through_its_six_hour_cache() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    write_blood_upstream(&home, "v0.0.28", "one", "first readme");

    lum_blood(&home)
        .args(["vscode", "install", "blood"])
        .assert()
        .success()
        .stdout("✓ blood: installed\n");
    let manifest: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    let version = manifest["version"].as_str().unwrap().to_owned();
    assert!(version.starts_with("0.0.0+blood.sha"), "{version}");
    assert!(!version.contains("0.0.28"), "{version}");
    home.put("list", &format!("anomalyco.blood@{version}\n"));
    assert_eq!(blood_state(&home), "installed");

    // A newer release within 6 hours is not checked, and the cache is never refetched.
    write_blood_upstream(&home, "v0.0.29", "two", "second readme");
    fs::remove_file(home.path("release.json")).unwrap();
    fs::remove_file(home.path("upstream.tar.gz")).unwrap();
    assert_eq!(blood_state(&home), "installed");
    lum_blood(&home)
        .args(["vscode", "install", "blood"])
        .assert()
        .success()
        .stdout("• blood: up to date\n");

    // Once the cache expires, the new grammar makes it outdated and update converges it.
    edit_cache(&home, |cache| {
        cache["checked_at"] = 1.into();
        cache["retry_after"] = 0.into();
    });
    write_blood_upstream(&home, "v0.0.29", "two", "second readme");
    assert_eq!(blood_state(&home), "outdated");
    lum_blood(&home)
        .args(["vscode", "status", "blood"])
        .assert()
        .success()
        .stdout(contains("State:             outdated"))
        .stdout(contains("Upstream:          blood v0.0.29"));
    lum_blood(&home)
        .args(["vscode", "update", "blood"])
        .assert()
        .success()
        .stdout(contains("✓ blood: updated"));
    let updated: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    let updated_version = updated["version"].as_str().unwrap().to_owned();
    assert_ne!(updated_version, version);
    home.put("list", &format!("anomalyco.blood@{updated_version}\n"));
    assert_eq!(blood_state(&home), "installed");

    // Another release whose grammar did not change is still the same version.
    write_blood_upstream(&home, "v0.0.30", "two", "third readme only changed");
    edit_cache(&home, |cache| cache["checked_at"] = 1.into());
    assert_eq!(blood_state(&home), "installed");
    lum_blood(&home)
        .args(["vscode", "status", "blood"])
        .assert()
        .success()
        .stdout(contains("Upstream:          blood v0.0.30"));
}

#[test]
fn blood_backs_off_failed_refreshes_and_falls_back_offline() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    write_blood_upstream(&home, "v0.0.28", "one", "readme");

    lum_blood(&home)
        .args(["vscode", "install", "blood"])
        .assert()
        .success();
    let manifest: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    let version = manifest["version"].as_str().unwrap().to_owned();
    home.put("list", &format!("anomalyco.blood@{version}\n"));

    // A failed refresh keeps the stale target and holds a retry backoff.
    edit_cache(&home, |cache| {
        cache["checked_at"] = 1.into();
        cache["retry_after"] = 0.into();
    });
    let missing = home.path("missing-release.json");
    lum_blood(&home)
        .env("LUM_VSCODE_TEST_BLOOD_RELEASE", &missing)
        .args(["vscode", "list"])
        .assert()
        .success();
    assert_eq!(blood_state(&home), "installed");
    let cache: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(cache_path(&home)).unwrap()).unwrap();
    assert_eq!(cache["checked_at"].as_u64(), Some(1));
    let retry_after = cache["retry_after"].as_u64().unwrap();
    assert!(retry_after > 1_000_000_000, "{retry_after}");
    assert_eq!(cache["tag"].as_str(), Some("v0.0.28"));

    // During the backoff a newer release is not fetched either.
    write_blood_upstream(&home, "v0.0.29", "two", "readme two");
    assert_eq!(blood_state(&home), "installed");

    // A machine that never fetched and is offline installs the bundled grammar and says so.
    let fresh = Home::new();
    fresh.program("bin/code", CODE);
    fresh.put("list", "");
    lum_blood(&fresh)
        .env("LUM_VSCODE_TEST_BLOOD_RELEASE", fresh.path("no-such-file"))
        .args(["vscode", "install", "blood"])
        .assert()
        .success()
        .stdout("✓ blood: installed\n");
    let bundled: serde_json::Value =
        serde_json::from_str(&packaged(&fresh, "package.json")).unwrap();
    let bundled_version = bundled["version"].as_str().unwrap();
    fresh.put("list", &format!("anomalyco.blood@{bundled_version}\n"));
    lum_blood(&fresh)
        .args(["vscode", "status", "blood"])
        .assert()
        .success()
        .stdout(contains("State:             installed"))
        .stdout(contains("bundled grammar from v0.0.26"));
}
