//! `lum macos`, with stand-ins for macOS's own programs.
#![cfg(unix)]

mod common;

use common::Home;
use predicates::str::contains;

#[cfg(not(target_os = "macos"))]
#[test]
fn it_is_refused_elsewhere() {
    for command in ["keyboard", "mouse", "rosetta"] {
        let error = contains("lum macos is only supported on macOS");
        Home::new().lum(&["macos", command]).code(1).stderr(error);
    }
}

#[cfg(target_os = "macos")]
mod on_macos {
    use predicates::prelude::*;

    use super::*;

    #[test]
    fn only_settings_that_differ_are_set() {
        let home = Home::new();
        // Like the real one it reads true as 1.
        home.program(
            "bin/defaults",
            r#"case "$1 $5" in
  read*) cat "$HOME/$3" ;;
  *true) echo 1 > "$HOME/$3" ;;
  *false) echo 0 > "$HOME/$3" ;;
  *) echo "$5" > "$HOME/$3" ;;
esac"#,
        );
        let writes = || {
            let calls = home.calls().into_iter();
            calls
                .filter(|call| call.starts_with("defaults write"))
                .collect::<Vec<_>>()
        };
        home.lum(&["macos", "keyboard", "--dry-run"])
            .success()
            .stdout(contains("• KeyRepeat: would set to 1 (fast)\n"));
        assert!(writes().is_empty());

        for (command, settings) in [("keyboard", 3), ("mouse", 5)] {
            home.lum(&["macos", command])
                .success()
                .stdout(contains("Note: log out and back in"));
            assert_eq!(writes().len(), settings);
            home.lum(&["macos", command])
                .success()
                .stdout(contains("✓").not().and(contains("Note").not()));
            assert!(writes().is_empty());
        }

        home.put("com.apple.mouse.scaling", "2.5\n");
        home.lum(&["macos", "mouse"]).success();
        assert_eq!(
            writes(),
            ["defaults write -g com.apple.mouse.scaling -float 3"]
        );
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn rosetta_is_installed_once() {
        let home = Home::new();
        home.program("bin/pkgutil", "[ -e \"$HOME/rosetta\" ]");
        home.program("bin/softwareupdate", "touch \"$HOME/rosetta\"");
        for (args, says) in [
            (
                &["macos", "rosetta", "--dry-run"][..],
                "• Rosetta: would install\n",
            ),
            (&["macos", "rosetta"], "✓ Installed Rosetta\n"),
            (&["macos", "rosetta"], "• Rosetta: already installed\n"),
        ] {
            home.lum(args).success().stdout(says);
        }
        let calls = home.calls().join("\n");
        let install = "softwareupdate --install-rosetta --agree-to-license";
        assert_eq!(calls.matches("softwareupdate").count(), 1, "{calls}");
        assert!(calls.contains(install), "{calls}");
    }
}
