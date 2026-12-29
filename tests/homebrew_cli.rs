//! `lum homebrew`, with a stand-in for `brew`.
#![cfg(unix)]
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

mod common;

use common::Home;
use predicates::str::contains;

const BREWFILE: &str = include_str!("../src/homebrew/config/Brewfile");

/// `brew`, for which `bundle` fails without lum's list. Markers name what is missing, extra or
/// outdated.
const BREW: &str = r#"for list; do :; done
if [ "$1" = bundle ]; then
  if [ -s "$list" ]; then cmp "$list" "$HOME/list" || exit 1; fi
  case "$2" in
    check)
      case "$*" in
        *--no-upgrade*) [ ! -e "$HOME/missing" ] || exit 1 ;;
        *) { [ ! -e "$HOME/missing" ] && [ ! -e "$HOME/outdated" ]; } || exit 1 ;;
      esac ;;
    cleanup)
      case "$*" in
        *--force*) rm -f "$HOME/extra" ;;
        *) [ ! -e "$HOME/extra" ] || exit 1 ;;
      esac ;;
    install) rm -f "$HOME/missing" "$HOME/outdated" ;;
  esac
fi"#;

fn home() -> Home {
    let home = Home::new();
    home.put("list", BREWFILE);
    home.put(".config/homebrew/Brewfile", BREWFILE);
    home
}

/// How `brew` was called, without the file that holds the list.
fn calls(home: &Home) -> Vec<String> {
    let calls = home.calls().into_iter();
    calls
        .map(|call| call.split(" --file ").next().unwrap().to_owned())
        .collect()
}

fn state(home: &Home) -> String {
    let output = home.lum(&["homebrew", "status"]).success();
    let text = String::from_utf8(output.get_output().stdout.clone()).unwrap();
    text.lines().next().unwrap_or_default().to_owned()
}

const INSTALL: [&str; 3] = [
    "brew analytics off",
    "brew bundle install --no-upgrade",
    "brew bundle cleanup --formula --cask --tap --force",
];

#[test]
fn list_and_config_show_the_brewfile_read_only() {
    let home = Home::new();
    home.lum(&["homebrew", "config"]).success().stdout(BREWFILE);
    let list = home.lum(&["homebrew", "list"]).success();
    let list = String::from_utf8(list.get_output().stdout.clone()).unwrap();
    assert!(list.starts_with("KIND     NAME\n"), "{list}");
    assert!(BREWFILE.contains("brew \"mpv\" if OS.mac?"));
    assert!(list.contains("formula  mpv\n"), "{list}");
    for cask in ["appcleaner", "mgba-app", "snes9x", "stencil-tern"] {
        assert!(list.contains(&format!("cask     {cask}\n")), "{list}");
    }
    assert!(!home.path(".config").exists());
    assert!(home.calls().is_empty());
}

#[test]
fn what_is_missing_is_installed_and_what_is_not_on_the_list_is_uninstalled() {
    let home = home();
    home.put("missing", "");
    home.put("extra", "");
    home.program("bin/brew", BREW);
    home.lum(&["homebrew", "install"]).success();
    assert_eq!(
        calls(&home),
        [
            "brew bundle check --verbose --no-upgrade",
            "brew bundle cleanup --formula --cask --tap",
            INSTALL[0],
            INSTALL[1],
            INSTALL[2],
        ]
    );
}

#[test]
fn a_second_install_says_it_is_up_to_date() {
    let home = home();
    home.program("bin/brew", BREW);
    home.lum(&["homebrew", "install"])
        .success()
        .stdout("• homebrew: up to date\n");
    assert_eq!(
        calls(&home),
        [
            "brew bundle check --verbose --no-upgrade",
            "brew bundle cleanup --formula --cask --tap",
        ]
    );
}

#[test]
fn an_update_upgrades_too() {
    let home = home();
    home.put("outdated", "");
    home.program("bin/brew", BREW);
    home.lum(&["homebrew", "update"]).success();
    let update = [
        "brew bundle check --no-upgrade",
        "brew bundle cleanup --formula --cask --tap",
        "brew bundle check --verbose",
        "brew bundle cleanup --formula --cask --tap",
        "brew analytics off",
        "brew bundle install --upgrade",
    ];
    assert_eq!(calls(&home), update);
}

#[test]
fn status_tells_whether_it_is_lums_and_complete() {
    let home = Home::new();
    assert!(state(&home).contains("not installed"));
    home.put("list", BREWFILE);
    home.program("bin/brew", BREW);
    assert!(state(&home).contains("not installed"));
    home.put(".config/homebrew/Brewfile", BREWFILE);
    assert!(state(&home).contains("installed"));
    home.put("missing", "");
    assert!(state(&home).contains("outdated"));
    std::fs::remove_file(home.path("missing")).unwrap();
    assert!(state(&home).contains("installed"));
    home.put("extra", "");
    assert!(state(&home).contains("outdated"));
    std::fs::remove_file(home.path("extra")).unwrap();
    assert!(state(&home).contains("installed"));
    std::fs::remove_file(home.path(".config/homebrew/Brewfile")).unwrap();
    home.put(".config/homebrew/mine", "mine");
    assert!(state(&home).contains("unmanaged"));
}

#[test]
fn config_folder_is_lums() {
    let home = Home::new();
    home.put("list", BREWFILE);
    home.program("bin/brew", BREW);
    home.put(".config/homebrew/mine", "mine");
    home.calls();
    home.lum(&["homebrew", "install"]).success();
    assert_eq!(home.read(".config/homebrew/Brewfile"), BREWFILE);
    assert!(!home.path(".config/homebrew/mine").exists());
    assert_eq!(
        calls(&home),
        [
            "brew bundle check --verbose --no-upgrade",
            "brew bundle cleanup --formula --cask --tap",
        ]
    );
    assert!(state(&home).contains("installed"));
}

#[test]
fn nothing_is_uninstalled_when_an_install_fails() {
    let home = home();
    home.put("missing", "");
    home.program(
        "bin/brew",
        &format!("{BREW}\n[ \"$2\" != install ] || exit 1"),
    );
    home.lum(&["homebrew", "install"])
        .code(1)
        .stderr(contains("brew bundle install failed"));
    assert_eq!(
        calls(&home),
        [
            "brew bundle check --verbose --no-upgrade",
            "brew bundle cleanup --formula --cask --tap",
            "brew analytics off",
            "brew bundle install --no-upgrade",
        ]
    );
}

#[test]
fn homebrew_itself_is_installed_first() {
    let home = home();
    home.program("bin/curl", "exit 1");
    home.lum(&["homebrew", "install"])
        .code(1)
        .stderr(contains("Homebrew's installer failed"));

    // The installer brings a `brew` that is not on PATH.
    home.program("installed/brew", BREW);
    let installer =
        r#"/bin/mkdir -p "$HOME/brew/bin" && /bin/mv "$HOME/installed/brew" "$HOME/brew/bin""#;
    home.put("installer", installer);
    home.program("bin/curl", "cat \"$HOME/installer\"");
    home.calls();
    home.lum(&["homebrew", "install"]).success();
    assert_eq!(calls(&home)[1..], INSTALL);
}

#[test]
fn a_dry_run_only_says_what_would_be_done() {
    let home = home();
    home.lum(&["homebrew", "install", "--dry-run"])
        .success()
        .stdout("• homebrew: would install Homebrew, and then all of lum's list\n");

    // Where there is something to do `brew` exits with 1, and says so.
    let says = r#"for list; do :; done
[ "$1" != bundle ] || cmp "$list" "$HOME/list" || exit 1
case "$2" in
  check|cleanup)
    [ "$2" = cleanup ] || exec >&2
    echo "$2, without an update: $HOMEBREW_NO_AUTO_UPDATE"
    echo "Run \`brew bundle $2 --force\` to do it."
    exit 1 ;;
esac"#;
    home.program("bin/brew", says);
    home.lum(&["homebrew", "install", "--dry-run"])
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

#[test]
fn an_uninstall_takes_the_list_and_all_that_was_on_it() {
    let home = home();
    home.program("bin/brew", BREW);
    home.lum(&["homebrew", "uninstall", "--dry-run"])
        .success()
        .stdout(contains("would delete"));
    assert!(home.path(".config/homebrew/Brewfile").exists());
    assert_eq!(calls(&home), ["brew bundle cleanup --formula --cask"]);

    home.lum(&["homebrew", "uninstall"]).success();
    assert!(!home.path(".config/homebrew").exists());
    assert_eq!(
        calls(&home),
        ["brew bundle cleanup --formula --cask --force"]
    );

    home.lum(&["homebrew", "uninstall"])
        .code(1)
        .stderr(contains("homebrew: lum has not installed it"));
}
