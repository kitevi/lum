//! `lum mise`, with a stand-in for `mise`.
#![cfg(unix)]

mod common;

use common::Home;
use predicates::str::contains;

const LIST: &str = include_str!("../src/mise/config/config.toml");

/// Answers mise's JSON queries, with entries when the matching marker file exists.
const MISE: &str = r#"case "$1" in
  ls)
    case "$*" in
      *--missing*) if [ -e "$HOME/missing" ]; then echo '{"node":[]}'; else echo '{}'; fi ;;
      *--prunable*) if [ -e "$HOME/extra" ]; then echo '{"jq":[]}'; else echo '{}'; fi ;;
      *--outdated*) if [ -e "$HOME/outdated" ]; then echo '{"node":[]}'; else echo '{}'; fi ;;
      *) echo '{}' ;;
    esac ;;
esac"#;

fn state(home: &Home) -> String {
    let output = home.lum(&["mise", "status"]).success();
    let text = String::from_utf8(output.get_output().stdout.clone()).unwrap();
    text.lines().next().unwrap_or_default().to_owned()
}

#[test]
fn the_list_is_all_that_mise_has() {
    let home = Home::new();
    home.put(".config/mise/config.toml", "mine");
    home.put(".config/mise/conf.d/mine.toml", "mine");
    // Where Homebrew puts it, as on a new Mac. A project in the folder it runs in would count too.
    home.program("brew/bin/mise", MISE);
    home.lum(&["mise", "install"]).success().stdout(
        "✓ mise: deleted conf.d
✓ mise: updated config.toml
",
    );
    assert_eq!(home.read(".config/mise/config.toml"), LIST);
    assert!(!home.path(".config/mise/conf.d").exists());
    assert_eq!(home.calls(), ["mise install --yes", "mise prune --yes"]);

    home.lum(&["mise", "install"]).success().stdout(
        "• mise: up to date
",
    );
    assert_eq!(
        home.calls(),
        [
            "mise ls --global --missing --json",
            "mise ls --global --prunable --json",
        ]
    );
}

#[test]
fn an_update_upgrades_too() {
    let home = Home::new();
    home.program("bin/mise", MISE);
    home.lum(&["mise", "install"]).success();
    home.calls();
    home.put("outdated", "");
    home.lum(&["mise", "update"]).success().stdout("");
    let calls = home.calls();
    assert_eq!(calls.last().map(String::as_str), Some("mise upgrade --yes"));
    assert!(
        calls
            .iter()
            .all(|call| { call == "mise upgrade --yes" || call.starts_with("mise ls ") }),
        "{calls:?}"
    );
}

#[test]
fn an_update_with_nothing_outdated_says_so() {
    let home = Home::new();
    home.program("bin/mise", MISE);
    home.lum(&["mise", "install"]).success();
    home.calls();
    home.lum(&["mise", "update"]).success().stdout(
        "• mise: up to date
",
    );
    assert!(home.calls().iter().all(|call| !call.ends_with("--yes")));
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
    home.program("bin/curl", "exit 1");
    home.lum(&["mise", "install"])
        .code(1)
        .stderr(contains("mise's installer failed"));
    home.lum(&["mise", "update"])
        .code(1)
        .stderr(contains("mise: lum has not installed it"));
    assert!(!home.path(".config").exists());
}

#[test]
fn mise_itself_is_installed_first() {
    let home = Home::new();
    home.program("installed/mise", MISE);
    let installer = r#"/bin/mkdir -p "$HOME/.local/bin" && /bin/mv "$HOME/installed/mise" "$HOME/.local/bin/mise""#;
    home.put("installer", installer);
    home.program("bin/curl", "cat \"$HOME/installer\"");
    home.calls();
    home.lum(&["mise", "install"]).success();
    let calls = home.calls();
    assert!(
        calls.iter().any(|call| call == "mise install --yes"),
        "{calls:?}"
    );
    assert!(
        calls.iter().any(|call| call == "mise prune --yes"),
        "{calls:?}"
    );
    assert_eq!(home.read(".config/mise/config.toml"), LIST);
}

#[test]
fn a_dry_run_only_says_what_would_be_done() {
    let home = Home::new();
    home.put(".config/mise/config.toml", "mine");
    home.program("bin/mise", "cat \"$MISE_CONFIG_DIR/config.toml\"");
    home.lum(&["mise", "install", "--dry-run"])
        .success()
        .stdout(contains("• mise: would update config.toml\n"))
        .stdout(contains(LIST));
    assert_eq!(home.read(".config/mise/config.toml"), "mine");
    assert_eq!(
        home.calls(),
        ["mise install --yes --dry-run", "mise prune --yes --dry-run"]
    );

    // mise keeps a link to every list it has seen. Once lum's is in place, that one will do.
    home.program(
        "bin/mise",
        r#"case "$1" in ls) echo '{}' ;; *) echo "[$MISE_CONFIG_DIR]" ;; esac"#,
    );
    home.lum(&["mise", "install"]).success();
    home.lum(&["mise", "install", "--dry-run"])
        .success()
        .stdout("• mise: up to date\n");
}

#[test]
fn an_uninstall_takes_the_list_and_all_that_was_on_it() {
    let home = Home::new();
    home.program("bin/mise", MISE);
    let uninstall = || home.lum(&["mise", "uninstall"]);
    home.put(".config/mise/config.toml", "mine");
    uninstall()
        .code(1)
        .stderr(contains("mise: lum has not installed it"));
    assert_eq!(home.read(".config/mise/config.toml"), "mine");
    assert!(home.calls().is_empty());

    home.lum(&["mise", "install"]).success();
    home.calls();
    uninstall().success();
    assert!(!home.path(".config/mise").exists());
    assert_eq!(home.calls(), ["mise prune --yes"]);
}

#[test]
fn status_tells_whether_it_is_lums_and_complete() {
    let home = Home::new();
    assert!(state(&home).contains("not installed"));
    home.program("bin/mise", MISE);
    assert!(state(&home).contains("not installed"));
    home.put(".config/mise/config.toml", "mine");
    assert!(state(&home).contains("unmanaged"));
    home.lum(&["mise", "install"]).success();
    assert!(state(&home).contains("installed"));
    home.put("missing", "");
    assert!(state(&home).contains("outdated"));
    std::fs::remove_file(home.path("missing")).unwrap();
    assert!(state(&home).contains("installed"));
    home.put("extra", "");
    assert!(state(&home).contains("outdated"));
}

#[test]
fn list_and_config_show_lums_tools_read_only() {
    let home = Home::new();
    home.lum(&["mise", "config"])
        .success()
        .stdout(LIST)
        .stdout(contains("conda:mpv"))
        .stdout(contains("conda:universal-ctags"))
        .stdout(contains("gem:fontist"));
    home.lum(&["mise", "list"])
        .success()
        .stdout(contains("NAME\nnode\n"))
        .stdout(contains("conda:bash\n"))
        .stdout(contains("conda:mpv\n"))
        .stdout(contains("conda:ffmpeg\n"))
        .stdout(contains("python\n"))
        .stdout(contains("yt-dlp\n"))
        .stdout(contains("conda:universal-ctags\n"))
        .stdout(contains("conda:htop\n"))
        .stdout(contains("blood\n"))
        .stdout(contains("ruby\n"))
        .stdout(contains("gem:fontist\n"));
    assert!(!home.path(".config").exists());
    assert!(home.calls().is_empty());
}
