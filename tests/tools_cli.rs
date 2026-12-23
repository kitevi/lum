#![cfg(any(target_os = "linux", target_os = "macos"))]

use std::{
    fs,
    path::{Path, PathBuf},
};

use assert_cmd::Command;
use predicates::str::contains;
use tempfile::TempDir;

/// Prints the store beside it, found as blood finds it: from its own path, symlinks resolved.
const BLOOD: &str = "#!/bin/sh\ncat \"$(dirname \"$(realpath \"$0\")\")/std-store/sysroot.k2\"\n";

fn lum_with_env(home: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("XDG_STATE_HOME", home.path().join("state"));
    cmd
}

/// lum that takes blood from `archive` instead of GitHub.
fn lum_with_blood(home: &TempDir, archive: &Path) -> Command {
    let mut cmd = lum_with_env(home);
    cmd.env("LUM_TOOLS_TEST_ARTIFACT_BLOOD", archive);
    cmd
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
fn tools_list_shows_the_catalog() {
    let home = TempDir::new().unwrap();

    lum_with_env(&home)
        .args(["tools", "list"])
        .assert()
        .success()
        .stdout(contains("blood"))
        .stdout(contains("not installed"));
}

#[test]
fn tools_rejects_unknown_tools() {
    let home = TempDir::new().unwrap();

    for command in ["status", "uninstall"] {
        lum_with_env(&home)
            .args(["tools", command, "scc"])
            .assert()
            .failure()
            .stderr(contains("unknown tool \"scc\" (available: blood)"));
    }
}

#[test]
fn tools_install_keeps_the_folder_and_links_the_binary() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");

    lum_with_blood(&home, &archive)
        .args(["tools", "install", "blood"])
        .assert()
        .success()
        .stdout(contains("Installed blood test"));

    assert_blood_prints(&home, "std 1");
    lum_with_blood(&home, &archive)
        .args(["tools", "status", "blood"])
        .assert()
        .success()
        .stdout(contains("Managed:           yes"))
        .stdout(contains("Exists:            yes"))
        .stdout(contains("Installed version: test"));
}

#[test]
fn tools_update_replaces_the_whole_folder() {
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
        .args(["tools", "install", "blood"])
        .assert()
        .success();

    lum_with_blood(&home, &new)
        .args(["tools", "update", "blood"])
        .assert()
        .success()
        .stdout(contains("already up to date"));
    assert_blood_prints(&home, "std 1");

    lum_with_blood(&home, &new)
        .args(["tools", "update", "blood", "--force"])
        .assert()
        .success()
        .stdout(contains("Updated blood"));
    assert_blood_prints(&home, "std 2");
    assert!(!folder(&home).join("share").exists());
}

#[test]
fn tools_update_that_fails_keeps_the_previous_version() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    let broken = write_archive(&home, "broken.tar.gz", &[("std-store/sysroot.k2", "std 2")]);
    lum_with_blood(&home, &archive)
        .args(["tools", "install", "blood"])
        .assert()
        .success();

    lum_with_blood(&home, &broken)
        .args(["tools", "update", "blood", "--force"])
        .assert()
        .failure()
        .stderr(contains("blood is not in broken.tar.gz"));

    assert_blood_prints(&home, "std 1");
    let left = fs::read_dir(folder(&home).parent().unwrap()).unwrap();
    assert_eq!(left.count(), 1, "the staging folder was left behind");
}

#[test]
fn tools_install_verifies_pinned_checksum_for_same_release() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    lum_with_blood(&home, &archive)
        .args(["tools", "install", "blood"])
        .assert()
        .success();

    write_blood(&home, "blood.tar.gz", "tampered");
    lum_with_blood(&home, &archive)
        .args(["tools", "install", "blood", "--force"])
        .assert()
        .failure()
        .stderr(contains("checksum mismatch"));
    assert_blood_prints(&home, "std 1");
}

#[test]
fn tools_sync_reinstalls_a_missing_tool_and_then_has_nothing_to_do() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    lum_with_blood(&home, &archive)
        .args(["tools", "sync"])
        .assert()
        .success()
        .stdout(contains("1 installed, 0 updated, 0 up to date"));

    fs::remove_dir_all(folder(&home)).unwrap();
    lum_with_blood(&home, &archive)
        .args(["tools", "sync"])
        .assert()
        .success()
        .stdout(contains("1 installed, 0 updated, 0 up to date"));
    assert_blood_prints(&home, "std 1");

    lum_with_blood(&home, &archive)
        .args(["tools", "sync"])
        .assert()
        .success()
        .stdout(contains("0 installed, 0 updated, 1 up to date"));
}

#[test]
fn tools_leaves_an_unmanaged_binary_alone_without_force() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    fs::create_dir_all(binary(&home).parent().unwrap()).unwrap();
    fs::write(binary(&home), "manual").unwrap();

    lum_with_blood(&home, &archive)
        .args(["tools", "install", "blood"])
        .assert()
        .failure()
        .stderr(contains("not managed by lum"));
    lum_with_blood(&home, &archive)
        .args(["tools", "sync"])
        .assert()
        .success()
        .stdout(contains("unmanaged at"));
    assert_eq!(fs::read_to_string(binary(&home)).unwrap(), "manual");

    lum_with_blood(&home, &archive)
        .args(["tools", "install", "blood", "--force"])
        .assert()
        .success();
    assert_blood_prints(&home, "std 1");
}

#[test]
fn tools_uninstall_removes_the_link_and_the_folder() {
    let home = TempDir::new().unwrap();
    let archive = write_blood(&home, "blood.tar.gz", "std 1");
    lum_with_blood(&home, &archive)
        .args(["tools", "install", "blood"])
        .assert()
        .success();

    lum_with_env(&home)
        .args(["tools", "uninstall", "blood"])
        .assert()
        .success()
        .stdout(contains("Uninstalled blood"));

    assert!(fs::symlink_metadata(binary(&home)).is_err());
    assert!(!folder(&home).exists());
    lum_with_env(&home)
        .args(["tools", "list"])
        .assert()
        .success()
        .stdout(contains("not installed"));
}
