//! `keyboard`, `mouse` and `rosetta`, with stand-ins for macOS's own programs.
#![cfg(target_os = "macos")]

mod common;

use common::Home;
use predicates::str::contains;

/// `defaults`, with each setting in a file of its own. Like the real one it reads true as 1.
const DEFAULTS: &str = r#"case "$1 $5" in
  read*) cat "$HOME/$3" ;;
  delete*) rm "$HOME/$3" ;;
  *true) echo 1 > "$HOME/$3" ;;
  *false) echo 0 > "$HOME/$3" ;;
  *) echo "$5" > "$HOME/$3" ;;
esac"#;

#[test]
fn only_settings_that_differ_are_set() {
    let home = Home::new();
    home.program("bin/defaults", DEFAULTS);
    // How `defaults` changed something since the last look.
    let changes = || {
        let calls = home.calls().into_iter();
        calls
            .filter(|call| !call.starts_with("defaults read"))
            .collect::<Vec<_>>()
    };
    home.lum(&["setup", "install", "keyboard", "--dry-run"])
        .success()
        .stdout(contains("• keyboard: would set KeyRepeat to 1 (fast)\n"));
    assert!(changes().is_empty());

    for (name, settings) in [("keyboard", 3), ("mouse", 5)] {
        assert!(
            home.listed("setup", name)
                .starts_with(&format!("{name} macos not installed partial "))
        );
        home.lum(&["setup", "install", name, "--yes"])
            .success()
            .stdout(contains("  Log out and back in for it.\n"));
        assert_eq!(changes().len(), settings);
        assert!(
            home.listed("setup", name)
                .starts_with(&format!("{name} macos installed partial "))
        );
        home.lum(&["setup", "install", name, "--yes"])
            .success()
            .stdout(format!("• {name}: up to date\n"));
        assert!(changes().is_empty());
    }

    home.put("com.apple.mouse.scaling", "2.5\n");
    home.lum(&["setup", "install", "mouse", "--yes"]).success();
    assert_eq!(
        changes(),
        ["defaults write -g com.apple.mouse.scaling -float 3"]
    );
}

#[test]
fn a_partial_setting_is_outdated_and_update_finishes_it() {
    let home = Home::new();
    home.program("bin/defaults", DEFAULTS);
    home.put("KeyRepeat", "1\n");
    assert!(
        home.listed("setup", "keyboard")
            .starts_with("keyboard macos outdated partial ")
    );
    home.lum(&["setup", "update", "keyboard", "--yes"])
        .success();
    assert!(
        home.listed("setup", "keyboard")
            .starts_with("keyboard macos installed partial ")
    );
}

#[test]
fn an_uninstall_leaves_other_values_alone() {
    let home = Home::new();
    home.program("bin/defaults", DEFAULTS);
    let uninstall = || home.lum(&["setup", "uninstall", "keyboard", "--yes"]);
    uninstall()
        .code(1)
        .stderr(contains("keyboard: lum has not installed it"));

    home.lum(&["setup", "install", "keyboard", "--yes"])
        .success();
    home.put("KeyRepeat", "2\n");
    uninstall()
        .success()
        .stdout(contains("✓ keyboard: deleted InitialKeyRepeat\n"));
    assert!(!home.path("InitialKeyRepeat").exists());
    assert_eq!(home.read("KeyRepeat"), "2\n");
}

#[cfg(target_arch = "aarch64")]
#[test]
fn rosetta_is_installed_once_and_for_good() {
    let home = Home::new();
    home.program("bin/pkgutil", "[ -e \"$HOME/rosetta\" ]");
    home.program("bin/softwareupdate", "touch \"$HOME/rosetta\"");
    for (args, says) in [
        (
            &["setup", "install", "rosetta", "--dry-run"][..],
            "• rosetta: would install Rosetta (accepts Apple's license)\n",
        ),
        (
            &["setup", "install", "rosetta", "--yes"],
            "✓ rosetta: installed Rosetta (accepts Apple's license)\n",
        ),
        (
            &["setup", "install", "rosetta", "--yes"],
            "• rosetta: up to date\n",
        ),
    ] {
        home.lum(args).success().stdout(says);
    }
    let calls = home.calls().join("\n");
    let install = "softwareupdate --install-rosetta --agree-to-license";
    assert_eq!(calls.matches("softwareupdate").count(), 1, "{calls}");
    assert!(calls.contains(install), "{calls}");

    home.lum(&["setup", "uninstall", "rosetta", "--yes"])
        .code(1)
        .stderr(contains("rosetta: macOS has no way to uninstall it"));
}
