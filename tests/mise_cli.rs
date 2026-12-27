//! `lum mise`, with a stand-in for `mise`.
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
    for says in ["✓ Updated config.toml\n", "• config.toml: up to date\n"] {
        home.lum(&["mise", "install"])
            .success()
            .stdout(contains(says));
        assert_eq!(home.read(".config/mise/config.toml"), LIST);
        assert!(!home.path(".config/mise/conf.d").exists());
        assert_eq!(home.calls(), ["mise install --yes", "mise prune --yes"]);
    }
}

#[test]
fn nothing_is_uninstalled_when_an_install_fails() {
    let home = Home::new();
    home.program("bin/mise", "exit 1");
    home.lum(&["mise", "install"])
        .code(1)
        .stderr(contains("mise install failed"));
    assert_eq!(home.calls(), ["mise install --yes"]);
}

#[test]
fn without_mise_nothing_changes() {
    let home = Home::new();
    home.lum(&["mise", "install"])
        .code(1)
        .stderr(contains("mise is not installed; "));
    assert!(!home.path(".config").exists());
}

#[test]
fn a_dry_run_only_says_what_would_be_done() {
    let home = Home::new();
    home.put(".config/mise/config.toml", "mine");
    home.program("bin/mise", "cat \"$MISE_CONFIG_DIR/config.toml\"");
    home.lum(&["mise", "install", "--dry-run"])
        .success()
        .stdout(contains("config.toml: would update"))
        .stdout(contains(LIST));
    assert_eq!(home.read(".config/mise/config.toml"), "mine");
    assert_eq!(
        home.calls(),
        ["mise install --yes --dry-run", "mise prune --yes --dry-run"]
    );
}
