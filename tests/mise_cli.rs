//! `lum dotfiles install mise`, with a stand-in for `mise`.
#![cfg(unix)]

mod common;

use common::Home;
use predicates::str::contains;

const LIST: &str = include_str!("../src/mise/config/config.toml");

#[test]
fn the_list_is_all_that_mise_has() {
    let home = Home::new();
    home.put(".config/mise/config.toml", "mine");
    home.put(".config/mise/conf.d/mine.toml", "mine");
    // Where Homebrew puts it, as on a new Mac. A project in the folder it runs in would count too.
    home.program("brew/bin/mise", "ls -A >> \"$HOME/calls\"");
    for says in ["✓ mise: deleted conf.d\n✓ mise: updated config.toml\n", ""] {
        home.lum(&["dotfiles", "install", "mise"])
            .success()
            .stdout(says);
        assert_eq!(home.read(".config/mise/config.toml"), LIST);
        assert!(!home.path(".config/mise/conf.d").exists());
        assert_eq!(home.calls(), ["mise install --yes", "mise prune --yes"]);
    }
}

#[test]
fn an_update_upgrades_too() {
    let home = Home::new();
    home.program("bin/mise", "");
    home.lum(&["dotfiles", "install", "mise"]).success();
    home.calls();
    home.lum(&["dotfiles", "update", "mise"])
        .success()
        .stdout("");
    assert_eq!(
        home.calls(),
        [
            "mise ls --global --missing",
            "mise install --yes",
            "mise upgrade --yes",
            "mise prune --yes",
        ]
    );
}

#[test]
fn nothing_is_uninstalled_when_an_install_fails() {
    let home = Home::new();
    home.program("bin/mise", "exit 1");
    home.lum(&["dotfiles", "install", "mise"])
        .code(1)
        .stderr(contains("mise install failed"));
    assert_eq!(home.calls(), ["mise install --yes"]);
}

#[test]
fn without_mise_nothing_changes() {
    let home = Home::new();
    home.lum(&["dotfiles", "install", "mise"])
        .code(1)
        .stderr(contains("mise: mise is not there; "));
    assert!(!home.path(".config").exists());
}

#[test]
fn a_dry_run_only_says_what_would_be_done() {
    let home = Home::new();
    home.put(".config/mise/config.toml", "mine");
    home.program("bin/mise", "cat \"$MISE_CONFIG_DIR/config.toml\"");
    home.lum(&["dotfiles", "install", "mise", "--dry-run"])
        .success()
        .stdout(contains("• mise: would update config.toml\n"))
        .stdout(contains(LIST));
    assert_eq!(home.read(".config/mise/config.toml"), "mine");
    assert_eq!(
        home.calls(),
        ["mise install --yes --dry-run", "mise prune --yes --dry-run"]
    );

    // mise keeps a link to every list it has seen. Once lum's is in place, that one will do.
    home.program("bin/mise", "echo \"[$MISE_CONFIG_DIR]\"");
    home.lum(&["dotfiles", "install", "mise"]).success();
    home.lum(&["dotfiles", "install", "mise", "--dry-run"])
        .success()
        .stdout("[]\n[]\n");
}

#[test]
fn an_uninstall_takes_the_list_and_all_that_was_on_it() {
    let home = Home::new();
    home.program("bin/mise", "");
    let uninstall = || home.lum(&["dotfiles", "uninstall", "mise"]);
    home.put(".config/mise/config.toml", "mine");
    uninstall()
        .code(1)
        .stderr(contains("mise: lum has not installed it"));
    assert_eq!(home.read(".config/mise/config.toml"), "mine");
    assert!(home.calls().is_empty());

    home.lum(&["dotfiles", "install", "mise"]).success();
    home.calls();
    uninstall().success();
    assert!(!home.path(".config/mise").exists());
    assert_eq!(home.calls(), ["mise prune --yes"]);
}

#[test]
fn list_tells_whether_it_is_lums_and_complete() {
    let home = Home::new();
    let is = |state: &str| {
        let line = home.listed("dotfiles", "mise");
        assert!(
            line.starts_with(&format!("mise list {state} full ")),
            "{line}"
        );
    };
    is("unavailable");
    home.program("bin/mise", "[ ! -e \"$HOME/missing\" ] || echo node");
    is("not installed");
    home.put(".config/mise/config.toml", "mine");
    is("unmanaged");
    home.lum(&["dotfiles", "install", "mise"]).success();
    is("installed");
    home.put("missing", "");
    is("outdated");
}
