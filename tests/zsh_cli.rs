//! `lum zsh`, and what zsh makes of its block.
#![cfg(any(target_os = "linux", target_os = "macos"))]

mod common;

use std::{fs, os::unix::fs::PermissionsExt};

use assert_cmd::{Command, cargo::cargo_bin};
use common::Home;
use predicates::prelude::*;
use predicates::str::contains;

fn block(text: &str) -> String {
    format!("# >>> lum >>>\n{text}# <<< lum <<<\n")
}

fn zprofile() -> String {
    block(include_str!("../src/zsh/config/.zprofile"))
}

fn zshrc() -> String {
    block(include_str!("../src/zsh/config/.zshrc"))
}

#[test]
fn lums_block_is_written_and_the_rest_stays() {
    let home = Home::new();
    home.put(".zshrc", "alias mine=true\n");
    home.lum(&["zsh", "install"])
        .success()
        .stdout(contains("Note: open a new shell"));
    assert_eq!(home.read(".zprofile"), zprofile());
    let written = format!("{}\nalias mine=true\n", zshrc());
    assert_eq!(home.read(".zshrc"), written);

    // An installer adds a line, and someone moves the block and changes it.
    let changed = written.replace("bindkey -v", "bindkey -e");
    home.put(".zshrc", &format!("above=1\n{changed}below=1\n"));
    home.lum(&["zsh", "install"]).success();
    let written = format!("above=1\n{written}below=1\n");
    assert_eq!(home.read(".zshrc"), written);

    home.lum(&["zsh", "install"])
        .success()
        .stdout(contains("✓").not().and(contains("Note").not()));
    assert_eq!(home.read(".zshrc"), written);
}

#[test]
fn half_a_block_is_left_for_the_user_to_fix() {
    let home = Home::new();
    home.put(".zshrc", "# >>> lum >>>\nalias mine=true\n");
    home.lum(&["zsh", "install"])
        .code(1)
        .stderr(contains(".zshrc: it has `# >>> lum >>>` without"));
    assert_eq!(home.read(".zshrc"), "# >>> lum >>>\nalias mine=true\n");
}

#[test]
fn a_dry_run_changes_nothing() {
    let home = Home::new();
    home.put(".zshrc", "mine");
    home.lum(&["zsh", "install", "--dry-run"])
        .success()
        .stdout(contains(".local/bin/lum: would install"))
        .stdout(contains(".zprofile: would update"))
        .stdout(contains(".zshrc: would update"));
    assert_eq!(home.read(".zshrc"), "mine");
    assert!(!home.path(".zprofile").exists() && !home.path(".local/bin").exists());
}

#[test]
fn lum_is_where_the_block_looks_for_it() {
    let home = Home::new();
    let lum = home.path(".local/bin/lum");
    home.lum(&["zsh", "install"]).success();
    assert_eq!(fs::read(&lum).unwrap(), fs::read(cargo_bin("lum")).unwrap());
    let mode = fs::metadata(&lum).unwrap().permissions().mode();
    assert_ne!(mode & 0o100, 0, "{mode:o}");

    // One that is there may be newer.
    fs::write(&lum, "another").unwrap();
    home.lum(&["zsh", "install"]).success();
    assert_eq!(home.read(".local/bin/lum"), "another");

    // One elsewhere on PATH would be hidden by a copy.
    let home = Home::new();
    home.program("bin/lum", "");
    home.lum(&["zsh", "install"]).success();
    assert!(!home.path(".local/bin").exists());
}

#[test]
fn zsh_opens_the_editor_that_is_there() {
    let Ok(zsh) = which::which("zsh") else {
        eprintln!("skipping zsh execution test: zsh not on PATH");
        return;
    };
    let home = Home::new();
    home.lum(&["zsh", "install"]).success();
    let lum = cargo_bin("lum");
    let path = std::env::join_paths([&home.path("bin"), lum.parent().unwrap()]).unwrap();

    // Each program says how it was called. VS Code comes second, and goes first.
    for (program, said) in [
        ("nvim", "nvim, nvim, nvim a b\n"),
        (
            "code",
            "code --wait --reuse-window, code --wait --reuse-window, code --reuse-window a b\n",
        ),
    ] {
        home.program(&format!("bin/{program}"), "echo \"${0##*/} $*\"");
        // A login shell that reads no files of its own: the .zprofile would add this system's PATH.
        Command::new(&zsh)
            .args(["-f", "-l", "-c"])
            .arg(r#"source "$HOME/.zshrc"; echo "$EDITOR, $VISUAL, $(vim a b)""#)
            .env("HOME", home.path(""))
            .env("PATH", &path)
            .env_remove("ZDOTDIR")
            .assert()
            .success()
            .stdout(said);
    }
}
