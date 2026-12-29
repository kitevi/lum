//! Names complete from lum's catalogs and from the user's config files.

use assert_cmd::{Command, assert::Assert};
use predicates::str::{PredicateStrExt, contains, is_empty};
use tempfile::TempDir;

/// What fish gets back for `line`, with lum's config files in `config`.
fn complete(config: &TempDir, line: &str) -> Assert {
    Command::cargo_bin("lum")
        .unwrap()
        .env("XDG_CONFIG_HOME", config.path())
        .args(["__complete_word__", "--shell", "fish", "--line", line])
        .assert()
        .success()
}

fn write_config(config: &TempDir, name: &str, content: &serde_json::Value) {
    let dir = config.path().join("lum");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join(name), content.to_string()).unwrap();
}

#[test]
fn catalog_names_complete_with_their_descriptions() {
    let config = TempDir::new().unwrap();
    for (line, candidate) in [
        ("lum radio play ", "drone\tRadCap Drone Ambient"),
        (
            "lum vscode install ",
            "blood\tVS Code extension: Blood syntax highlighting",
        ),
        ("lum vscode uninstall blood ", "ctagapult\t"),
        ("lum configuration install ", "tern\tTern, a terminal"),
        ("lum setup install ", "zsh\t"),
        ("lum env unset ", "baro\tBARO_DB_URL"),
    ] {
        complete(&config, line).stdout(contains(candidate));
    }
}

#[test]
fn identities_complete_from_the_git_id_config() {
    let config = TempDir::new().unwrap();
    let folder = config.path().join("work");
    write_config(
        &config,
        "git-identities.json",
        &serde_json::json!({ "identities": [{
            "name": "work",
            "author_name": "Jane Doe",
            "email": "jane@company.com",
            "domain": "gitlab.company.com",
            "folders": [folder]
        }]}),
    );
    complete(&config, "lum git-id public-key ").stdout(contains("work\tjane@company.com"));
}

#[test]
fn other_values_complete_nothing_and_urls_complete_files() {
    let config = TempDir::new().unwrap();
    for line in [
        "lum yt video --height ",
        "lum backup restore roms ",
        "lum env set openrouter ",
        "lum vol set ",
    ] {
        complete(&config, line).stdout(is_empty().trim());
    }
    // URLs may also be files holding a list of them.
    complete(&config, "lum yt audio ").stdout(contains("\u{1}files"));
}
