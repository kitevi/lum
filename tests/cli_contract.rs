//! Process-level contracts for lum's CLI parser surface: completion scripts,
//! the usage spec endpoint, and root help/version/error behavior.

use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;

#[test]
fn completions_bash_emits_usage_callback_script() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["__completions", "bash"])
        .assert()
        .success()
        .stdout(predicates::str::contains("__complete_word__"));
}

#[test]
fn completions_generate_for_every_supported_shell() {
    for shell in ["bash", "elvish", "fish", "powershell", "zsh"] {
        Command::cargo_bin("lum")
            .unwrap()
            .args(["__completions", shell])
            .assert()
            .success()
            .stdout(predicates::str::contains("__complete_word__"));
    }
}

#[test]
fn completions_rejects_unsupported_shell() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["__completions", "nu"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicates::str::contains("invalid value"));
}

#[test]
fn every_command_declares_its_effect() {
    let output = Command::cargo_bin("lum")
        .unwrap()
        .arg("__usage_spec__")
        .output()
        .unwrap();
    let spec: usage_parser::Spec = String::from_utf8(output.stdout).unwrap().parse().unwrap();
    let mut missing = Vec::new();
    without_effect(&spec.cmd, "lum", &mut missing);
    assert!(
        missing.is_empty(),
        "commands without an effect: {missing:?}"
    );
}

/// The commands under `cmd` that run something but do not say what it does to the world.
fn without_effect(cmd: &usage_parser::SpecCommand, path: &str, missing: &mut Vec<String>) {
    if cmd.subcommands.is_empty() && cmd.effect.is_none() {
        missing.push(path.to_owned());
    }
    for (name, sub) in &cmd.subcommands {
        without_effect(sub, &format!("{path} {name}"), missing);
    }
}

#[test]
fn usage_spec_endpoint_emits_kdl() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["__usage_spec__"])
        .assert()
        .success()
        .stdout(predicates::str::contains("lum"))
        .stdout(predicates::str::contains("radio"))
        .stdout(predicates::str::contains("git-id"));
}

#[test]
fn bare_lum_prints_help_to_stderr_and_exits_2() {
    Command::cargo_bin("lum")
        .unwrap()
        .assert()
        .failure()
        .code(2)
        .stdout(predicates::str::is_empty())
        .stderr(predicates::str::contains("radio"))
        .stderr(predicates::str::contains("Usage"));
}

#[test]
fn help_prints_public_commands_and_hides_internal_ones() {
    Command::cargo_bin("lum")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::contains("radio"))
        .stdout(predicates::str::contains("git-id"))
        .stdout(predicates::str::contains("repos").not())
        .stdout(predicates::str::contains("__completions").not())
        .stdout(predicates::str::contains("__radio_direct_runner").not())
        .stdout(predicates::str::contains("__git_credential").not())
        .stdout(predicates::str::contains("__status_tray").not());
}

#[test]
fn config_command_is_gone() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["config", "list"])
        .assert()
        .code(2)
        .stderr(predicates::str::contains(
            "unrecognized subcommand 'config'",
        ));
}

#[test]
fn packages_command_is_gone() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["packages", "list"])
        .assert()
        .code(2)
        .stderr(predicates::str::contains(
            "unrecognized subcommand 'packages'",
        ));
}

#[test]
fn radio_help_offers_its_commands() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["radio", "--help"])
        .assert()
        .success()
        .stdout(predicates::str::contains("  list "))
        .stdout(predicates::str::contains("  play "))
        .stdout(predicates::str::contains("  random "))
        .stdout(predicates::str::contains("  status "))
        .stdout(predicates::str::contains("  stop "));
}

#[test]
fn radio_list_shows_station_tags() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["radio", "list"])
        .assert()
        .success()
        .stdout(predicates::str::contains("concr  RadCap Musique Concrète"))
        .stdout(predicates::str::contains("concrète, acousmatic, collage"))
        .stdout(predicates::str::contains("Play a random").not())
        .stdout(predicates::str::contains("ytlf").not())
        .stdout(predicates::str::contains("aphx").not());
}

#[test]
fn radio_rejects_a_removed_youtube_station() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["radio", "play", "ytlf"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicates::str::contains(
            "unknown station \"ytlf\" (available: ",
        ))
        .stderr(predicates::str::contains("concr"));
}

#[test]
fn radio_takes_no_bare_station_code() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["radio", "nope"])
        .assert()
        .code(2)
        .stderr(predicates::str::contains("unrecognized subcommand 'nope'"));
}

#[test]
fn radio_fails_before_starting_anything_without_ffplay() {
    let state = tempfile::TempDir::new().unwrap();
    for args in [&["radio", "play", "concr"][..], &["radio", "random"][..]] {
        Command::cargo_bin("lum")
            .unwrap()
            .env("PATH", "")
            .env("XDG_STATE_HOME", state.path())
            .args(args)
            .assert()
            .failure()
            .code(1)
            .stderr(predicates::str::contains("ffplay not found on PATH"));
    }
    assert!(!state.path().join("lum").join("radio-player.json").exists());
}

#[test]
fn invalid_flag_exits_2_with_stderr_diagnostic() {
    Command::cargo_bin("lum")
        .unwrap()
        .arg("--definitely-invalid")
        .assert()
        .failure()
        .code(2)
        .stderr(predicates::str::contains("unexpected argument"));
}

#[test]
fn a_mistyped_flag_is_an_error_rather_than_a_value() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["radio", "play", "--hiden"])
        .assert()
        .failure()
        .code(2)
        .stderr(predicates::str::contains("unexpected argument '--hiden'"));
}

#[cfg(not(target_os = "macos"))]
#[test]
fn status_tray_reports_platform_support() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["__status_tray"])
        .assert()
        .failure()
        .code(1)
        .stderr(predicates::str::contains(
            "the status tray is only supported on macOS",
        ));
}

#[test]
fn repos_command_is_gone() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["repos", "scan"])
        .assert()
        .code(2)
        .stderr(predicates::str::contains("unrecognized subcommand 'repos'"));
}
