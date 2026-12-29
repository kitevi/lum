//! `lum dotfiles install homebrew`, with a stand-in for `brew`.
#![cfg(target_os = "macos")]

mod common;

use common::Home;
use predicates::str::contains;

/// `brew`, for which `bundle` fails without lum's list.
const BREW: &str = r#"for list; do :; done
[ "$1" != bundle ] || cmp "$list" "$HOME/list" || exit 1"#;

fn home() -> Home {
    let home = Home::new();
    home.put("list", include_str!("../src/homebrew/config/Brewfile"));
    home
}

/// How `brew` was called, without the file that holds the list.
fn calls(home: &Home) -> Vec<String> {
    let calls = home.calls().into_iter();
    calls
        .map(|call| call.split(" --file ").next().unwrap().to_owned())
        .collect()
}

const INSTALL: [&str; 3] = [
    "brew analytics off",
    "brew bundle install --no-upgrade",
    "brew bundle cleanup --formula --cask --tap --force",
];

#[test]
fn what_is_missing_is_installed_and_what_is_not_on_the_list_is_uninstalled() {
    let home = home();
    home.program("bin/brew", BREW);
    home.lum(&["dotfiles", "install", "homebrew"]).success();
    assert_eq!(calls(&home), INSTALL);
}

#[test]
fn an_update_upgrades_too() {
    let home = home();
    home.program("bin/brew", BREW);
    home.lum(&["dotfiles", "update", "homebrew"]).success();
    let update = [
        "brew bundle check --no-upgrade",
        INSTALL[0],
        "brew bundle install --upgrade",
        INSTALL[2],
    ];
    assert_eq!(calls(&home), update);
}

#[test]
fn list_tells_whether_all_of_the_list_is_there() {
    let home = home();
    let is = |state: &str| {
        let line = home.listed("dotfiles", "homebrew");
        assert!(
            line.starts_with(&format!("homebrew list {state} full ")),
            "{line}"
        );
    };
    is("not installed");
    home.program("bin/brew", BREW);
    is("installed");
    home.program("bin/brew", "exit 1");
    is("outdated");
}

#[test]
fn nothing_is_uninstalled_when_an_install_fails() {
    let home = home();
    home.program("bin/brew", "[ \"$2\" != install ]");
    home.lum(&["dotfiles", "install", "homebrew"])
        .code(1)
        .stderr(contains("brew bundle install failed"));
    assert_eq!(calls(&home), INSTALL[..2]);
}

#[test]
fn homebrew_itself_is_installed_first() {
    let home = home();
    home.program("bin/curl", "exit 1");
    home.lum(&["dotfiles", "install", "homebrew"])
        .code(1)
        .stderr(contains("Homebrew's installer failed"));

    // The installer brings a `brew` that is not on PATH.
    home.program("installed/brew", BREW);
    let installer =
        r#"/bin/mkdir -p "$HOME/brew/bin" && /bin/mv "$HOME/installed/brew" "$HOME/brew/bin""#;
    home.put("installer", installer);
    home.program("bin/curl", "cat \"$HOME/installer\"");
    home.calls();
    home.lum(&["dotfiles", "install", "homebrew"]).success();
    assert_eq!(calls(&home)[1..], INSTALL);
}

#[test]
fn a_dry_run_only_says_what_would_be_done() {
    let home = home();
    home.lum(&["dotfiles", "install", "homebrew", "--dry-run"])
        .success()
        .stdout("• homebrew: would install Homebrew, and then all of lum's list\n");

    // Where there is something to do `brew` exits with 1, and check says so on stderr.
    let says = r#"[ "$2" = cleanup ] || exec >&2
echo "$2, without an update: $HOMEBREW_NO_AUTO_UPDATE"
echo "Run \`brew bundle $2 --force\` to do it."
exit 1"#;
    home.program("bin/brew", &format!("{BREW}\n{says}"));
    home.lum(&["dotfiles", "install", "homebrew", "--dry-run"])
        .success()
        .stdout("check, without an update: 1\ncleanup, without an update: 1\n");
    assert_eq!(
        calls(&home),
        [
            "brew bundle check --verbose --no-upgrade",
            "brew bundle cleanup --formula --cask --tap",
        ]
    );
}
