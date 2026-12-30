//! The commands that `lum vscode`, `lum configuration` and `lum setup` share. What each item does has a
//! test file of its own.
#![cfg(any(target_os = "linux", target_os = "macos"))]

mod common;

use common::Home;
use predicates::prelude::*;
use predicates::str::{contains, starts_with};

/// VS Code's `code` with an old version of lum's extension, and mise with lum's list. Both have
/// noted no call.
fn home() -> Home {
    let home = Home::new();
    home.program(
        "bin/code",
        "[ \"$1\" != --list-extensions ] || echo kitevi.ctagapult@1.0.0+sha00000000",
    );
    home.program("bin/mise", "case \"$1\" in ls) echo '{}' ;; esac");
    home.program("bin/zsh", "");
    home.program(
        "bin/tern",
        r#"case "$1 $2" in
  "plugin list") printf '{"plugins":[]}' ;;
  "plugin install"|"plugin remove") ;;
  *) exit 1 ;;
esac"#,
    );
    home.lum(&["mise", "install"]).success();
    home.calls();
    home
}

#[test]
fn a_list_is_in_order_of_category_and_name() {
    let home = home();
    for (group, column, some) in [
        ("vscode", "VERSION  ", &["blood", "ctagapult"][..]),
        ("configuration", "OWNERSHIP", &["mpv", "tern"]),
        (
            "setup",
            "OWNERSHIP",
            &["zsh", "disable-k1", "keyboard", "mouse", "rosetta"],
        ),
    ] {
        let list = home.lum(&[group, "list"]).success().stderr("");
        let list = String::from_utf8(list.get_output().stdout.clone()).unwrap();
        let (header, rows) = list.split_once('\n').unwrap();
        assert_eq!(
            header,
            format!("NAME             CATEGORY   STATE          {column}  DESCRIPTION")
        );
        let rows: Vec<_> = rows.lines().map(|row| (&row[17..27], &row[..16])).collect();
        assert!(rows.is_sorted(), "{list}");
        let names: Vec<_> = rows.iter().map(|(_, name)| name.trim_end()).collect();
        assert!(some.iter().all(|name| names.contains(name)), "{list}");
    }
}

#[test]
fn an_update_without_names_is_for_what_lum_installed() {
    let home = home();
    home.lum(&["vscode", "update"]).success().stderr("").stdout(
        "✓ ctagapult: updated
  Open VS Code windows keep the old one until they are reloaded.\n",
    );
    assert!(!home.path(".local/share/lum").exists());

    // Setup does too: what lum set up is updated, what it did not is left alone.
    home.lum(&["setup", "install", "zsh", "--yes"]).success();
    home.calls();
    home.lum(&["setup", "update", "--yes"])
        .success()
        .stderr("")
        .stdout("• zsh: up to date\n");
}

#[test]
fn one_that_fails_does_not_stop_the_others() {
    let home = home();
    home.lum(&["configuration", "install", "mpv", "tern"])
        .code(1)
        .stdout(contains("✓ tern: installed theme"))
        .stderr(starts_with("mpv: mpv is not on PATH").and(contains("failed: mpv\n")));

    // The error of a single one is all there is to say.
    home.lum(&["configuration", "install", "mpv"])
        .code(1)
        .stderr(contains("mpv is not on PATH").and(contains("failed: ").not()));
}

#[test]
fn a_name_that_the_group_does_not_have_stops_everything() {
    let home = home();
    for (args, says) in [
        (
            &["vscode", "install", "ctagapult", "zsh"][..],
            "zsh is a setup item; use `lum setup install zsh`",
        ),
        (
            &["setup", "install", "zsh", "ctagapult"],
            "ctagapult is a vscode item; use `lum vscode install ctagapult`",
        ),
        (
            &["setup", "install", "mpv"],
            "mpv is a configuration item; use `lum configuration install mpv`",
        ),
        (
            &["configuration", "install", "zsh"],
            "zsh is a setup item; use `lum setup install zsh`",
        ),
        (
            &["vscode", "install", "zsh"],
            "zsh is a setup item; use `lum setup install zsh`",
        ),
        (
            &["vscode", "status", "mise"],
            "mise has its own command; use `lum mise status`",
        ),
        (
            &["setup", "status", "homebrew"],
            "homebrew has its own command; use `lum homebrew status`",
        ),
    ] {
        home.lum(args).code(1).stdout("").stderr(contains(says));
    }
    for args in [
        &["setup", "uninstall", "zsh", "nope"][..],
        &["setup", "status", "nope"],
        &["configuration", "status", "nope"],
    ] {
        home.lum(args)
            .code(1)
            .stdout("")
            .stderr(contains("unknown name \"nope\" (available: "));
    }
    assert!(!home.path(".zshrc").exists() && home.path(".config/mise").exists());
    assert!(home.calls().is_empty());
}

#[test]
fn platform_items_are_visible_and_unavailable_elsewhere() {
    let home = Home::new();
    let list = home.lum(&["setup", "list"]).success();
    let list = String::from_utf8(list.get_output().stdout.clone()).unwrap();
    for name in ["zsh", "disable-k1", "keyboard", "mouse", "rosetta"] {
        assert!(list.contains(name), "{list}");
    }
    if !cfg!(target_os = "macos") {
        for name in ["keyboard", "mouse", "rosetta"] {
            assert!(
                home.listed("setup", name)
                    .starts_with(&format!("{name} macos unavailable ")),
                "{name} was not listed unavailable"
            );
            home.lum(&["setup", "status", name])
                .success()
                .stdout(contains("unavailable (only supported on macOS)"));
            home.lum(&["setup", "install", name])
                .code(1)
                .stderr(contains("only supported on macOS"));
            home.lum(&["setup", "update", name])
                .code(1)
                .stderr(contains("unavailable (only supported on macOS)"));
            home.lum(&["setup", "uninstall", name])
                .code(1)
                .stderr(contains("only supported on macOS"));
        }
    }
}

#[test]
fn status_shows_what_an_install_would_do() {
    let home = home();
    home.lum(&["vscode", "status", "ctagapult"])
        .success()
        .stdout("State:             outdated\n• ctagapult: would update\n");
    assert!(!home.calls().iter().any(|call| call.contains("--install")));
    Home::new()
        .lum(&["vscode", "status", "ctagapult"])
        .success()
        .stdout("State:             unavailable (VS Code's `code` is not on PATH)\n");
}
