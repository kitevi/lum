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
    home.lum(&["dotfiles", "install", "keyboard", "--dry-run"])
        .success()
        .stdout(contains("• keyboard: would set KeyRepeat to 1 (fast)\n"));
    assert!(changes().is_empty());

    for (name, settings) in [("keyboard", 3), ("mouse", 5)] {
        assert!(
            home.listed("dotfiles", name)
                .starts_with(&format!("{name} macos not installed partial "))
        );
        home.lum(&["dotfiles", "install", name])
            .success()
            .stdout(contains("  Log out and back in for it.\n"));
        assert_eq!(changes().len(), settings);
        assert!(
            home.listed("dotfiles", name)
                .starts_with(&format!("{name} macos installed partial "))
        );
        home.lum(&["dotfiles", "install", name])
            .success()
            .stdout(format!("• {name}: up to date\n"));
        assert!(changes().is_empty());
    }

    home.put("com.apple.mouse.scaling", "2.5\n");
    home.lum(&["dotfiles", "install", "mouse"]).success();
    assert_eq!(
        changes(),
        ["defaults write -g com.apple.mouse.scaling -float 3"]
    );
}

#[test]
fn an_uninstall_leaves_other_values_alone() {
    let home = Home::new();
    home.program("bin/defaults", DEFAULTS);
    let uninstall = || home.lum(&["dotfiles", "uninstall", "keyboard"]);
    uninstall()
        .code(1)
        .stderr(contains("keyboard: lum has not installed it"));

    home.lum(&["dotfiles", "install", "keyboard"]).success();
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
            &["dotfiles", "install", "rosetta", "--dry-run"][..],
            "• rosetta: would install\n",
        ),
        (
            &["dotfiles", "install", "rosetta"],
            "✓ rosetta: installed\n",
        ),
        (
            &["dotfiles", "install", "rosetta"],
            "• rosetta: up to date\n",
        ),
    ] {
        home.lum(args).success().stdout(says);
    }
    let calls = home.calls().join("\n");
    let install = "softwareupdate --install-rosetta --agree-to-license";
    assert_eq!(calls.matches("softwareupdate").count(), 1, "{calls}");
    assert!(calls.contains(install), "{calls}");

    home.lum(&["dotfiles", "uninstall", "rosetta"])
        .code(1)
        .stderr(contains("rosetta: macOS has no way to uninstall it"));
}
