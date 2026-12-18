//! Process-level contracts for `lum shaping` that need neither root nor a network.

#![cfg(any(target_os = "linux", target_os = "macos"))]

use assert_cmd::Command;
use predicates::str::contains;
use tempfile::TempDir;

fn shaping(state: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env("XDG_STATE_HOME", state.path());
    cmd.arg("shaping");
    cmd
}

#[test]
fn shaping_help_lists_its_commands() {
    let state = TempDir::new().unwrap();
    shaping(&state)
        .arg("--help")
        .assert()
        .success()
        .stdout(contains("  on "))
        .stdout(contains("  off "))
        .stdout(contains("  status "))
        .stdout(contains("  test "));
}

#[test]
fn shaping_on_help_documents_the_forwarded_command() {
    let state = TempDir::new().unwrap();
    shaping(&state)
        .args(["on", "--help"])
        .assert()
        .success()
        .stdout(contains("COMMAND"))
        .stdout(contains("--interface"));
}

#[test]
fn shaping_off_without_shaping_changes_nothing() {
    let state = TempDir::new().unwrap();
    shaping(&state)
        .arg("off")
        .assert()
        .success()
        .stdout(contains("Shaping is not on."));
}

#[test]
fn shaping_test_rejects_out_of_range_durations() {
    let state = TempDir::new().unwrap();
    shaping(&state)
        .args(["test", "--seconds", "500"])
        .assert()
        .code(2)
        .stderr(contains("expected a whole number from 5 to 120"));
}
