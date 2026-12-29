//! `lum vscode`, with a stand-in for VS Code's `code`.
#![cfg(unix)]

mod common;

use std::{fs, io};

use common::Home;
use predicates::str::contains;

/// Lists the extensions in `list`, and keeps the package it is given.
const CODE: &str = r#"case "$1" in
  --list-extensions) cat "$HOME/list" ;;
  --install-extension) cp "$2" "$HOME/ctagapult.vsix" ;;
esac"#;

/// A file of the package that `code` was given.
fn packaged(home: &Home, path: &str) -> String {
    let vsix = fs::File::open(home.path("ctagapult.vsix")).unwrap();
    let mut vsix = zip::ZipArchive::new(vsix).unwrap();
    let file = vsix.by_name(&format!("extension/{path}")).unwrap();
    io::read_to_string(file).unwrap()
}

#[test]
fn vs_code_gets_the_extension_once() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    home.lum(&["vscode", "install", "--dry-run"])
        .success()
        .stdout("• Ctagapult: would install\n");
    assert!(!home.path("ctagapult.vsix").exists());
    home.lum(&["vscode", "install"])
        .success()
        .stdout("✓ Installed Ctagapult\n");

    let manifest: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    for file in ["main", "icon"] {
        let path = manifest[file].as_str().unwrap().trim_start_matches("./");
        assert!(!packaged(&home, path).is_empty());
    }
    let version = manifest["version"].as_str().unwrap();
    assert_ne!(version, "0.0.0");

    fs::remove_file(home.path("ctagapult.vsix")).unwrap();
    home.put("list", &format!("kitevi.ctagapult@{version}\n"));
    home.lum(&["vscode", "install"])
        .success()
        .stdout("• Ctagapult: up to date\n");
    assert!(!home.path("ctagapult.vsix").exists());

    home.put("list", "kitevi.ctagapult@1.0.1\n");
    home.lum(&["vscode", "install"]).success().stdout(contains(
        "✓ Updated Ctagapult\nNote: reload open VS Code windows",
    ));
}

#[test]
fn without_vs_code_there_is_nothing_to_give_it_to() {
    Home::new()
        .lum(&["vscode", "install"])
        .code(1)
        .stderr(contains("VS Code's `code` is not on PATH"));
}
