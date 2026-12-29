//! lum's VS Code extensions, with a stand-in for VS Code's `code`.
#![cfg(unix)]

mod common;

use std::{fs, io};

use common::Home;
use predicates::str::contains;

/// Lists the extensions in `list`, and keeps the package it is given.
const CODE: &str = r#"case "$1" in
  --list-extensions) cat "$HOME/list" ;;
  --install-extension) cp "$2" "$HOME/installed.vsix" ;;
esac"#;

/// A file of the package that `code` was given.
fn packaged(home: &Home, path: &str) -> String {
    let vsix = fs::File::open(home.path("installed.vsix")).unwrap();
    let mut vsix = zip::ZipArchive::new(vsix).unwrap();
    let file = vsix.by_name(&format!("extension/{path}")).unwrap();
    io::read_to_string(file).unwrap()
}

#[test]
fn vs_code_gets_ctagapult_once() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    home.lum(&["vscode", "install", "ctagapult", "--dry-run"])
        .success()
        .stdout("• ctagapult: would install\n");
    assert!(!home.path("installed.vsix").exists());
    home.lum(&["vscode", "install", "ctagapult"])
        .success()
        .stdout("✓ ctagapult: installed\n");

    let manifest: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    for file in ["main", "icon"] {
        let path = manifest[file].as_str().unwrap().trim_start_matches("./");
        assert!(!packaged(&home, path).is_empty());
    }
    assert!(!packaged(&home, "README.md").is_empty());
    assert!(
        manifest["categories"]
            .as_array()
            .is_some_and(|it| !it.is_empty())
    );
    assert!(
        manifest["keywords"]
            .as_array()
            .is_some_and(|it| !it.is_empty())
    );
    assert!(manifest["repository"]["url"].is_string());
    let version = manifest["version"].as_str().unwrap();
    assert!(version.starts_with("1.0.0+sha"), "{version}");

    fs::remove_file(home.path("installed.vsix")).unwrap();
    home.put("list", &format!("kitevi.ctagapult@{version}\n"));
    home.lum(&["vscode", "install", "ctagapult"])
        .success()
        .stdout("• ctagapult: up to date\n");
    assert!(!home.path("installed.vsix").exists());
    assert!(
        home.listed("vscode", "ctagapult")
            .starts_with("ctagapult extension installed ")
    );

    home.put("list", "kitevi.ctagapult@1.0.0+sha00000000\n");
    assert!(
        home.listed("vscode", "ctagapult")
            .starts_with("ctagapult extension outdated ")
    );
    home.lum(&["vscode", "update", "ctagapult"])
        .success()
        .stdout(contains(
            "✓ ctagapult: updated\n  Open VS Code windows keep the old one",
        ));
}

#[test]
fn vs_code_gets_blood_syntax_highlighting() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    home.lum(&["vscode", "install", "blood"])
        .success()
        .stdout("✓ blood: installed\n");

    let manifest: serde_json::Value =
        serde_json::from_str(&packaged(&home, "package.json")).unwrap();
    assert_eq!(manifest["publisher"], "anomalyco");
    assert_eq!(manifest["name"], "blood");
    assert_eq!(manifest["icon"], "icon.svg");
    assert_eq!(manifest["contributes"]["grammars"][0]["language"], "blood");
    let version = manifest["version"].as_str().unwrap();
    assert!(version.starts_with("0.1.0+blood.0.0.26.sha"), "{version}");
    for file in [
        "icon.svg",
        "blood.tmLanguage.json",
        "language-configuration.json",
        "LICENSE",
        "README.md",
    ] {
        assert!(!packaged(&home, file).is_empty(), "{file}");
    }

    home.put("list", &format!("anomalyco.blood@{version}\n"));
    home.lum(&["vscode", "install", "blood"])
        .success()
        .stdout("• blood: up to date\n");
    assert!(
        home.listed("vscode", "blood")
            .starts_with("blood extension installed ")
    );
}

#[test]
fn install_without_names_gives_every_extension() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "");
    home.lum(&["vscode", "install", "--dry-run"])
        .success()
        .stdout("• blood: would install\n• ctagapult: would install\n");
    home.lum(&["vscode", "install"])
        .success()
        .stdout("✓ blood: installed\n✓ ctagapult: installed\n");
}

#[test]
fn vs_code_is_told_to_uninstall_the_extension() {
    let home = Home::new();
    home.program("bin/code", CODE);
    home.put("list", "vscodevim.vim@1.33.1\n");
    for command in ["update", "uninstall"] {
        home.lum(&["vscode", command, "ctagapult"])
            .code(1)
            .stderr(contains("ctagapult: lum has not installed it"));
    }
    home.put("list", "kitevi.ctagapult@1.0.1\n");
    home.calls();
    home.lum(&["vscode", "uninstall", "ctagapult"])
        .success()
        .stdout("✓ ctagapult: uninstalled\n");
    assert_eq!(
        home.calls()[1..],
        ["code --uninstall-extension kitevi.ctagapult"]
    );
}

#[test]
fn without_vs_code_there_is_nothing_to_give_it_to() {
    let home = Home::new();
    assert!(
        home.listed("vscode", "ctagapult")
            .starts_with("ctagapult extension unavailable ")
    );
    assert!(
        home.listed("vscode", "blood")
            .starts_with("blood extension unavailable ")
    );
    home.lum(&["vscode", "install", "ctagapult"])
        .code(1)
        .stderr(contains("ctagapult: VS Code's `code` is not on PATH"));
}
