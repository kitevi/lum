//! `zsh`, and what zsh makes of its block.
#![cfg(any(target_os = "linux", target_os = "macos"))]

mod common;

use std::{fs, os::unix::fs::PermissionsExt};

use assert_cmd::{Command, cargo::cargo_bin};
use common::Home;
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
    home.lum(&["dotfiles", "install", "zsh"])
        .success()
        .stdout(contains("  Open a new shell for it."));
    assert_eq!(home.read(".zprofile"), zprofile());
    let written = format!("{}\nalias mine=true\n", zshrc());
    assert_eq!(home.read(".zshrc"), written);

    // An installer adds a line, and someone moves the block and changes it.
    let changed = written.replace("bindkey -v", "bindkey -e");
    home.put(".zshrc", &format!("above=1\n{changed}below=1\n"));
    home.lum(&["dotfiles", "install", "zsh"]).success();
    let written = format!("above=1\n{written}below=1\n");
    assert_eq!(home.read(".zshrc"), written);

    home.lum(&["dotfiles", "install", "zsh"])
        .success()
        .stdout("• zsh: up to date\n");
    assert_eq!(home.read(".zshrc"), written);

    home.lum(&["dotfiles", "uninstall", "zsh"])
        .success()
        .stdout(contains("✓ zsh: deleted lum's block in"));
    assert_eq!(home.read(".zprofile"), "");
    assert_eq!(home.read(".zshrc"), "above=1\n\nalias mine=true\nbelow=1\n");
    home.lum(&["dotfiles", "uninstall", "zsh"])
        .code(1)
        .stderr(contains("zsh: lum has not installed it"));
}

#[test]
fn half_a_block_is_left_for_the_user_to_fix() {
    let home = Home::new();
    home.put(".zshrc", "# >>> lum >>>\nalias mine=true\n");
    home.lum(&["dotfiles", "install", "zsh"])
        .code(1)
        .stderr(contains(".zshrc: it has `# >>> lum >>>` without"));
    assert_eq!(home.read(".zshrc"), "# >>> lum >>>\nalias mine=true\n");
    assert!(!home.path(".zprofile").exists() && !home.path(".local/bin").exists());
}

#[test]
fn list_tells_whether_the_block_is_lums_latest() {
    let home = Home::new();
    let is = |state: &str| {
        let line = home.listed("dotfiles", "zsh");
        assert!(
            line.starts_with(&format!("zsh config {state} partial ")),
            "{line}"
        );
    };
    home.put(".zshrc", "alias mine=true\n");
    is("not installed");
    home.lum(&["dotfiles", "install", "zsh"]).success();
    is("installed");
    home.put(".zshrc", &zshrc().replace("bindkey -v", "bindkey -e"));
    is("outdated");
}

#[test]
fn a_dry_run_changes_nothing() {
    let home = Home::new();
    home.put(".zshrc", "mine");
    home.lum(&["dotfiles", "install", "zsh", "--dry-run"])
        .success()
        .stdout(format!(
            "• zsh: would install {0}/.local/bin/lum
• zsh: would update {0}/.zprofile
• zsh: would update {0}/.zshrc\n",
            home.path("").display().to_string().trim_end_matches('/')
        ));
    assert_eq!(home.read(".zshrc"), "mine");
    assert!(!home.path(".zprofile").exists() && !home.path(".local/bin").exists());
}

#[test]
fn lum_is_where_the_block_looks_for_it() {
    let home = Home::new();
    let lum = home.path(".local/bin/lum");
    home.lum(&["dotfiles", "install", "zsh"]).success();
    assert_eq!(fs::read(&lum).unwrap(), fs::read(cargo_bin("lum")).unwrap());
    let mode = fs::metadata(&lum).unwrap().permissions().mode();
    assert_ne!(mode & 0o100, 0, "{mode:o}");

    // One that is there may be newer.
    fs::write(&lum, "another").unwrap();
    home.lum(&["dotfiles", "install", "zsh"]).success();
    assert_eq!(home.read(".local/bin/lum"), "another");

    // One elsewhere on PATH would be hidden by a copy.
    let home = Home::new();
    home.program("bin/lum", "");
    home.lum(&["dotfiles", "install", "zsh"]).success();
    assert!(!home.path(".local/bin").exists());
}

#[test]
fn zsh_opens_the_editor_that_is_there() {
    let Ok(zsh) = which::which("zsh") else {
        eprintln!("skipping zsh execution test: zsh not on PATH");
        return;
    };
    let home = Home::new();
    home.lum(&["dotfiles", "install", "zsh"]).success();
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
