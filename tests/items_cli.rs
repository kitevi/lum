//! The commands that `lum packages` and `lum dotfiles` share. What each item does has a test file
//! of its own.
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
        "[ \"$1\" != --list-extensions ] || echo kitevi.ctagapult@1.0.1",
    );
    home.program("bin/mise", "");
    home.lum(&["dotfiles", "install", "mise"]).success();
    home.calls();
    home
}

#[test]
fn a_list_is_in_order_of_category_and_name() {
    let home = home();
    for (group, column, some) in [
        ("packages", "VERSION  ", ["ctagapult", "dmca-sans-serif"]),
        ("dotfiles", "OWNERSHIP", ["zsh", "mise"]),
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
fn an_update_without_names_is_for_the_packages_that_lum_installed() {
    let home = home();
    home.lum(&["packages", "update"])
        .success()
        .stderr("")
        .stdout(
            "✓ ctagapult: updated
  Open VS Code windows keep the old one until they are reloaded.\n",
        );
    assert!(!home.path(".local/share/lum").exists());

    // It could take something of the user's, so what to update has to be named.
    home.lum(&["dotfiles", "update"]).code(2);
}

#[test]
fn one_that_fails_does_not_stop_the_others() {
    let home = home();
    home.program("bin/mise", "exit 1");
    home.lum(&["dotfiles", "install", "mise", "zsh"])
        .code(1)
        .stdout(contains("✓ zsh: updated "))
        .stderr(starts_with("mise: mise install failed").and(contains("failed: mise\n")));

    // The error of a single one is all there is to say.
    home.lum(&["dotfiles", "install", "mise"])
        .code(1)
        .stderr(contains("mise: mise install failed").and(contains("failed: ").not()));
}

#[test]
fn a_name_that_the_group_does_not_have_stops_everything() {
    let home = home();
    for (args, unknown) in [
        (&["packages", "update", "ctagapult", "zsh"][..], "zsh"),
        (&["dotfiles", "install", "zsh", "ctagapult"], "ctagapult"),
        (&["dotfiles", "uninstall", "mise", "nope"], "nope"),
        (&["dotfiles", "status", "nope"], "nope"),
    ] {
        home.lum(args)
            .code(1)
            .stdout("")
            .stderr(contains(format!("unknown name \"{unknown}\" (available: ")));
    }
    assert!(!home.path(".zshrc").exists() && home.path(".config/mise").exists());
    assert!(home.calls().is_empty());
}

#[test]
fn what_is_for_macos_is_unknown_elsewhere() {
    for (group, only) in [
        ("packages", &["octomac"][..]),
        ("dotfiles", &["homebrew", "keyboard", "mouse"]),
    ] {
        let known = Home::new().lum(&[group, "status", ""]).code(1);
        let known = String::from_utf8(known.get_output().stderr.clone()).unwrap();
        for name in only {
            assert_eq!(known.contains(name), cfg!(target_os = "macos"), "{known}");
        }
    }
}

#[test]
fn status_shows_what_an_install_would_do() {
    let home = home();
    home.lum(&["packages", "status", "ctagapult"])
        .success()
        .stdout("State:             outdated\n• ctagapult: would update\n");
    assert!(!home.calls().iter().any(|call| call.contains("--install")));
    Home::new()
        .lum(&["packages", "status", "ctagapult"])
        .success()
        .stdout("State:             unavailable (VS Code's `code` is not on PATH)\n");
}
