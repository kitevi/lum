#![cfg(any(target_os = "linux", target_os = "macos"))]

mod common;

use std::{
    fs, io,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
};

use assert_cmd::Command;
use common::listed;
use predicates::str::contains;
use tempfile::TempDir;

/// Prints the store beside it, found as blood finds it: from its own path, symlinks resolved.
const BLOOD: &str = "#!/bin/sh\ncat \"$(dirname \"$(realpath \"$0\")\")/std-store/sysroot.k2\"\n";

/// Stands in for VS Code's `code`, with its extensions in `list`. Like the real one, it keeps a
/// newer version unless told otherwise, and exits with 0 all the same.
const CODE: &str = r#"#!/bin/sh
PATH=/usr/bin:/bin
cd "$(dirname "$0")" || exit 1
case "$1" in
  --list-extensions) cat list ;;
  --install-extension)
    [ "$3" = --force ] || exit 0
    cp "$2" extension.vsix
    echo anomalyco.blood@0.0.1 > list ;;
  --uninstall-extension) : > list ;;
esac
"#;

/// lum with nothing of this machine's own environment. The PATH is a folder of the test's own, so
/// lum never reaches the VS Code of this machine.
fn lum_with_env(home: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env_clear()
        .env("HOME", home.path())
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("PATH", home.path().join("path"));
    cmd
}

/// lum that takes blood from `archive`, and its extension from a local folder, instead of GitHub.
fn lum_with_blood(home: &TempDir, archive: &Path) -> Command {
    let mut cmd = lum_with_env(home);
    cmd.env("LUM_TOOLS_TEST_ARTIFACT_BLOOD", archive)
        .env("LUM_TOOLS_TEST_EXTENSION_BLOOD", home.path().join("vscode"));
    cmd
}

/// Puts a VS Code that has `extensions` on lum's PATH.
fn write_code(home: &TempDir, extensions: &str) {
    let path = home.path().join("path");
    fs::create_dir_all(&path).unwrap();
    fs::write(path.join("list"), extensions).unwrap();
    fs::write(path.join("code"), CODE).unwrap();
    fs::set_permissions(path.join("code"), fs::Permissions::from_mode(0o755)).unwrap();
}

fn extensions(home: &TempDir) -> String {
    fs::read_to_string(home.path().join("path/list")).unwrap()
}

/// A stand-in for the folder of blood's extension in its repository.
fn write_extension(home: &TempDir, manifest: &str) {
    let folder = home.path().join("vscode");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("package.json"), manifest).unwrap();
    fs::write(folder.join("blood.tmLanguage.json"), "grammar").unwrap();
}

/// The package that `code` was given, and the manifest in it.
fn packaged(home: &TempDir) -> (zip::ZipArchive<fs::File>, serde_json::Value) {
    let vsix = fs::File::open(home.path().join("path/extension.vsix")).unwrap();
    let mut vsix = zip::ZipArchive::new(vsix).unwrap();
    let manifest = vsix.by_name("extension/package.json").unwrap();
    let manifest = serde_json::from_reader(manifest).unwrap();
    (vsix, manifest)
}

/// A stand-in for an upstream archive, which holds its files without a top-level folder.
fn write_archive(home: &TempDir, name: &str, files: &[(&str, &str)]) -> PathBuf {
    let path = home.path().join(name);
    let encoder = flate2::write::GzEncoder::new(
        fs::File::create(&path).unwrap(),
        flate2::Compression::fast(),
    );
    let mut archive = tar::Builder::new(encoder);
    for (file, contents) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(contents.len() as u64);
        header.set_mode(0o755);
        archive
            .append_data(&mut header, file, contents.as_bytes())
            .unwrap();
    }
    archive.into_inner().unwrap().finish().unwrap();
    path
}

fn write_blood(home: &TempDir, name: &str, store: &str) -> PathBuf {
    write_archive(
        home,
        name,
        &[("blood", BLOOD), ("std-store/sysroot.k2", store)],
    )
}

fn binary(home: &TempDir) -> PathBuf {
    home.path().join("data/lum/bin/blood")
}

fn folder(home: &TempDir) -> PathBuf {
    home.path().join("data/lum/tools/blood")
}

/// Runs the installed blood, which prints its store.
fn assert_blood_prints(home: &TempDir, store: &'static str) {
    Command::new(binary(home)).assert().success().stdout(store);
}

#[test]
fn tools_install_keeps_the_folder_and_links_the_binary() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");

    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success()
        .stdout(contains(format!(
            "\u{2713} blood: installed 0.0.1 in {}",
            binary(&home).display()
        )));

    assert_blood_prints(&home, "std 1");
    lum_with_blood(&home, &archive)
        .args(["packages", "status", "blood"])
        .assert()
        .success()
        .stdout(contains("State:             installed"))
        .stdout(contains("Installed version: 0.0.1"))
        .stdout(contains("Latest version:    0.0.1"));
}

#[test]
fn tools_install_by_force_replaces_the_whole_folder() {
    let home = TempDir::new().unwrap();
    let old = write_archive(
        &home,
        "old.tar.gz",
        &[
            ("blood", BLOOD),
            ("std-store/sysroot.k2", "std 1"),
            ("share/gone", ""),
        ],
    );
    let new = write_blood(&home, "new.tar.gz", "std 2");
    lum_with_blood(&home, &old)
        .args(["packages", "install", "blood"])
        .assert()
        .success();

    lum_with_blood(&home, &new)
        .args(["packages", "update", "blood"])
        .assert()
        .success()
        .stdout(contains("\u{2022} blood: up to date"));
    assert_blood_prints(&home, "std 1");

    lum_with_blood(&home, &new)
        .args(["packages", "install", "blood", "--force"])
        .assert()
        .success()
        .stdout(contains("\u{2713} blood: updated 0.0.1 -> 0.0.1"));
    assert_blood_prints(&home, "std 2");
    assert!(!folder(&home).join("share").exists());
}

#[test]
fn tools_install_that_fails_keeps_the_previous_version() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    let broken = write_archive(&home, "broken.tar.gz", &[("std-store/sysroot.k2", "std 2")]);
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success();

    lum_with_blood(&home, &broken)
        .args(["packages", "install", "blood", "--force"])
        .assert()
        .failure()
        .stderr(contains("blood: blood is not in broken.tar.gz"));

    assert_blood_prints(&home, "std 1");
    let left = fs::read_dir(folder(&home).parent().unwrap()).unwrap();
    assert_eq!(left.count(), 1, "the staging folder was left behind");
}

#[test]
fn tools_install_verifies_pinned_checksum_for_same_release() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success();

    write_blood(&home, "blood.tar.gz", "tampered");
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood", "--force"])
        .assert()
        .failure()
        .stderr(contains("checksum mismatch"));
    assert_blood_prints(&home, "std 1");
}

#[test]
fn tools_update_brings_back_a_missing_tool_and_then_has_nothing_to_do() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    let update = || {
        lum_with_blood(&home, &archive)
            .args(["packages", "update"])
            .assert()
            .success()
    };
    assert!(
        listed(lum_with_env(&home), "packages", "blood").starts_with("blood tool not installed - ")
    );
    update().stdout("");
    assert!(!folder(&home).exists());

    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success();
    assert!(
        listed(lum_with_env(&home), "packages", "blood").starts_with("blood tool installed 0.0.1 ")
    );
    fs::remove_dir_all(folder(&home)).unwrap();
    assert!(listed(lum_with_env(&home), "packages", "blood").starts_with("blood tool missing - "));

    update().stdout(contains("\u{2713} blood: installed 0.0.1 in"));
    assert_blood_prints(&home, "std 1");
    update().stdout(contains("\u{2022} blood: up to date"));
}

#[test]
fn tools_leave_an_unmanaged_binary_alone_without_force() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    fs::create_dir_all(binary(&home).parent().unwrap()).unwrap();
    fs::write(binary(&home), "manual").unwrap();
    assert!(
        listed(lum_with_env(&home), "packages", "blood").starts_with("blood tool unmanaged - ")
    );

    for command in ["install", "update", "uninstall"] {
        lum_with_blood(&home, &archive)
            .args(["packages", command, "blood"])
            .assert()
            .failure()
            .stderr(contains("lum "));
    }
    lum_with_blood(&home, &archive)
        .args(["packages", "update"])
        .assert()
        .success();
    assert_eq!(fs::read_to_string(binary(&home)).unwrap(), "manual");

    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood", "--force"])
        .assert()
        .success();
    assert_blood_prints(&home, "std 1");
}

#[test]
fn tools_uninstall_removes_the_link_and_the_folder() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success();

    lum_with_env(&home)
        .args(["packages", "uninstall", "blood"])
        .assert()
        .success()
        .stdout(contains(format!(
            "\u{2713} blood: deleted {} and {}",
            binary(&home).display(),
            folder(&home).display()
        )));

    assert!(fs::symlink_metadata(binary(&home)).is_err());
    assert!(!folder(&home).exists());
    assert!(
        listed(lum_with_env(&home), "packages", "blood").starts_with("blood tool not installed - ")
    );
}

const MANIFEST: &str =
    r#"{"name":"blood","publisher":"anomalyco","version":"0.1.0","engines":{"vscode":"^1.70.0"}}"#;

#[test]
fn tools_install_gives_vs_code_the_extension_in_the_version_of_the_tool() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    write_code(&home, "vscodevim.vim@1.33.1\n");
    write_extension(&home, MANIFEST);

    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success()
        .stdout(contains("blood: installed its VS Code extension 0.0.1"));

    let (mut vsix, manifest) = packaged(&home);
    assert_eq!(manifest["version"], "0.0.1");
    assert_eq!(manifest["engines"]["vscode"], "^1.70.0");
    let grammar = vsix.by_name("extension/blood.tmLanguage.json").unwrap();
    assert_eq!(io::read_to_string(grammar).unwrap(), "grammar");
    let icon = format!("extension/{}", manifest["icon"].as_str().unwrap());
    let icon = vsix.by_name(&icon).unwrap();
    assert!(io::read_to_string(icon).unwrap().starts_with("<svg"));

    lum_with_blood(&home, &archive)
        .args(["packages", "status", "blood"])
        .assert()
        .success()
        .stdout(contains("VS Code extension: installed (0.0.1)"));
}

#[test]
fn tools_leave_the_extension_an_icon_of_its_own() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    write_code(&home, "");
    let manifest = r#"{"name":"blood","publisher":"anomalyco","icon":"own.png"}"#;
    write_extension(&home, manifest);
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success();
    assert_eq!(packaged(&home).1["icon"], "own.png");
}

#[test]
fn tools_update_adds_the_extension_to_a_tool_that_is_up_to_date() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    write_extension(&home, MANIFEST);
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success()
        .stdout(contains("Its VS Code extension is left out: "));

    write_code(&home, "");
    lum_with_blood(&home, &archive)
        .args(["packages", "update", "blood", "--dry-run"])
        .assert()
        .success()
        .stdout("\u{2022} blood: would install its VS Code extension 0.0.1\n");
    assert_eq!(extensions(&home), "");

    for outcome in [
        "\u{2713} blood: installed its VS Code extension 0.0.1\n",
        "\u{2022} blood: up to date\n",
    ] {
        lum_with_blood(&home, &archive)
            .args(["packages", "update", "blood"])
            .assert()
            .success()
            .stdout(outcome);
    }
}

#[test]
fn tools_update_an_older_extension_and_leave_a_newer_one_alone() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    write_extension(&home, MANIFEST);
    write_code(&home, "anomalyco.blood@0.0.0\n");
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success()
        .stdout(contains("updated its VS Code extension 0.0.0 -> 0.0.1"))
        .stdout(contains("  Open VS Code windows keep the old one"));

    write_code(&home, "anomalyco.blood@0.1.0\n");
    for command in ["install", "update", "uninstall"] {
        lum_with_blood(&home, &archive)
            .args(["packages", command, "blood"])
            .assert()
            .success()
            .stdout(contains("0.1.0 is newer than 0.0.1 and stays"));
        assert_eq!(extensions(&home), "anomalyco.blood@0.1.0\n");
    }

    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood", "--force"])
        .assert()
        .success()
        .stdout(contains("updated its VS Code extension 0.1.0 -> 0.0.1"));
    assert_eq!(extensions(&home), "anomalyco.blood@0.0.1\n");
}

#[test]
fn tools_install_without_an_extension_that_lum_cannot_package() {
    for (manifest, reason) in [
        (
            r#"{"name":"blood","publisher":"anomalyco","main":"./out/extension.js"}"#,
            "anomalyco.blood runs code now",
        ),
        (
            r#"{"name":"blood","publisher":"blood-lang"}"#,
            "editors/textmate holds blood-lang.blood now",
        ),
    ] {
        let home = TempDir::new().unwrap();
        let archive = write_blood(&home, "blood.tar.gz", "std 1");
        write_code(&home, "");
        write_extension(&home, manifest);

        lum_with_blood(&home, &archive)
            .args(["packages", "install", "blood"])
            .assert()
            .success()
            .stdout(contains("blood: installed 0.0.1 in"))
            .stderr(contains(reason));
        assert_blood_prints(&home, "std 1");
        assert_eq!(extensions(&home), "");
    }
}

#[test]
fn tools_uninstall_removes_the_extension() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    write_code(&home, "");
    write_extension(&home, MANIFEST);
    lum_with_blood(&home, &archive)
        .args(["packages", "install", "blood"])
        .assert()
        .success();
    assert_eq!(extensions(&home), "anomalyco.blood@0.0.1\n");

    lum_with_env(&home)
        .args(["packages", "uninstall", "blood"])
        .assert()
        .success()
        .stdout(contains("blood: uninstalled its VS Code extension"));
    assert_eq!(extensions(&home), "");
}
