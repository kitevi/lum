//! `mpv` and `tern` in folders of the test's own, with files in place of GitHub, of
//! a Tern window, and of mise with Fontist.
#![cfg(any(target_os = "linux", target_os = "macos"))]

mod common;

use std::{
    collections::BTreeMap,
    fs,
    os::unix::fs::{PermissionsExt, symlink},
    path::{Path, PathBuf},
    time::Duration,
};

use assert_cmd::Command;
use common::listed;
use predicates::prelude::*;
use predicates::str::{contains, is_match};
use serde_json::Value;
use tempfile::TempDir;

/// The apps lum has a configuration for on this system.
const APPS: &[&str] = &["mpv", "tern"];

/// The commit every repository is at, and one that comes after it.
const COMMIT: &str = "0123456789abcdef";
const NEWER: &str = "89abcdef01234567";

/// The repositories of mpv's scripts in lum's order, each with what is in it.
const REPOSITORIES: [(&str, &[(&str, &str)]); 5] = [
    (
        "UOSC",
        &[
            ("src/uosc/main.lua", "-- uosc"),
            ("src/uosc/lib/text.lua", "-- text"),
            ("src/fonts/uosc_icons.otf", "icons"),
            ("src/fonts/uosc_textures.ttf", "textures"),
            ("README.md", "not taken"),
        ],
    ),
    (
        "THUMBFAST",
        &[
            ("thumbfast.lua", "-- thumbfast"),
            ("README.md", "not taken"),
        ],
    ),
    (
        "MPV_GALLERY_VIEW",
        &[
            ("scripts/playlist-view.lua", "-- playlist view"),
            ("scripts/gallery-thumbgen.lua", "-- thumbgen"),
            ("scripts/contact-sheet.lua", "not taken"),
            ("script-modules/gallery.lua", "-- gallery"),
        ],
    ),
    (
        "MPV_IMAGE_VIEWER",
        &[
            ("scripts/status-line.lua", "-- status line"),
            ("scripts/minimap.lua", "not taken"),
        ],
    ),
    (
        "MPV_SPONSORBLOCK",
        &[
            ("sponsorblock.lua", "-- sponsorblock"),
            ("sponsorblock_shared/main.lua", "-- shared"),
            ("sponsorblock_shared/sponsorblock.py", "# python"),
        ],
    ),
];

/// What an install takes from them, by its path in mpv's folder.
const SCRIPTS: [(&str, &str); 15] = [
    ("scripts/uosc/main.lua", "-- uosc"),
    ("scripts/uosc/lib/text.lua", "-- text"),
    ("fonts/uosc_icons.otf", "icons"),
    ("fonts/uosc_textures.ttf", "textures"),
    ("scripts/thumbfast.lua", "-- thumbfast"),
    ("scripts/playlist-view.lua", "-- playlist view"),
    ("scripts/gallery-thumbgen-1.lua", "-- thumbgen"),
    ("scripts/gallery-thumbgen-2.lua", "-- thumbgen"),
    ("scripts/gallery-thumbgen-3.lua", "-- thumbgen"),
    ("scripts/gallery-thumbgen-4.lua", "-- thumbgen"),
    ("script-modules/gallery.lua", "-- gallery"),
    ("scripts/status-line.lua", "-- status line"),
    ("scripts/sponsorblock.lua", "-- sponsorblock"),
    ("scripts/sponsorblock_shared/main.lua", "-- shared"),
    ("scripts/sponsorblock_shared/sponsorblock.py", "# python"),
];

fn archive(home: &TempDir, name: &str) -> PathBuf {
    home.path().join(format!("{name}.tar.gz"))
}

/// Pack a repository as GitHub does: everything in one folder named for the commit.
fn publish(home: &TempDir, name: &str, commit: &str, files: &[(&str, &str)]) {
    let file = fs::File::create(archive(home, name)).unwrap();
    let encoder = flate2::write::GzEncoder::new(file, flate2::Compression::default());
    let mut builder = tar::Builder::new(encoder);
    for (path, text) in files {
        let mut header = tar::Header::new_gnu();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        let path = format!("repository-{commit}/{path}");
        builder
            .append_data(&mut header, path, text.as_bytes())
            .unwrap();
    }
    builder.into_inner().unwrap().finish().unwrap();
}

/// Stand-ins for the apps whose configuration the tests install, and for mise's Fontist calls.
fn targets(home: &TempDir) {
    let bin = home.path().join("bin");
    fs::create_dir_all(&bin).unwrap();
    let mpv = bin.join("mpv");
    fs::write(&mpv, "#!/bin/sh\n").unwrap();
    fs::set_permissions(&mpv, fs::Permissions::from_mode(0o755)).unwrap();
    let tern = bin.join("tern");
    fs::write(
        &tern,
        r#"#!/bin/sh
PATH=/usr/bin:/bin; export PATH
echo "$*" >> "$HOME/tern-calls"
plugins="${TERN_CONFIG_DIR:-$HOME/config/tern}/plugins"
case "$1 $2" in
  "plugin list")
    printf '{"plugins":['
    sep=''
    if [ -d "$plugins" ]; then
      for file in "$plugins"/*/plugin.toml; do
        [ -f "$file" ] || continue
        id=$(sed -n 's/^id *= *"\([^"]*\)".*/\1/p' "$file" | head -n 1)
        [ -n "$id" ] || continue
        printf '%s{"id":"%s"}' "$sep" "$id"
        sep=','
      done
    fi
    printf ']}\n'
    ;;
  "plugin install")
    src="$3"
    if [ ! -f "$src/plugin.toml" ]; then
      echo "no plugin.toml" >&2
      exit 1
    fi
    id=$(sed -n 's/^id *= *"\([^"]*\)".*/\1/p' "$src/plugin.toml" | head -n 1)
    mkdir -p "$plugins"
    rm -rf "$plugins/$id"
    cp -R "$src" "$plugins/$id"
    ;;
  "plugin remove")
    id="$3"
    if [ -d "$plugins/$id" ] && [ ! -L "$plugins/$id" ]; then
      rm -rf "$plugins/$id"
    elif [ -e "$plugins/$id" ] || [ -L "$plugins/$id" ]; then
      rm -f "$plugins/$id"
    else
      echo "no plugin $id" >&2
      exit 1
    fi
    ;;
  *)
    echo "unexpected tern call: $*" >&2
    exit 1
    ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&tern, fs::Permissions::from_mode(0o755)).unwrap();
    let mise = bin.join("mise");
    fs::write(
        &mise,
        r#"#!/bin/sh
echo "$*" >> "$HOME/mise-calls"
case "$*" in
  "exec -- fontist status DMCA Sans Serif")
    [ -e "$HOME/font-installed" ] ;;
  "exec -- fontist install DMCA Sans Serif --location user --update-fontconfig")
    if [ -e "$HOME/font-fails" ]; then
      echo "fontist install failed" >&2
      exit 1
    fi
    : > "$HOME/font-installed" ;;
  *) exit 1 ;;
esac
"#,
    )
    .unwrap();
    fs::set_permissions(&mise, fs::Permissions::from_mode(0o755)).unwrap();
}

/// A home folder with the font installed and every repository published.
fn home() -> TempDir {
    let home = TempDir::new().unwrap();
    targets(&home);
    fs::write(home.path().join("font-installed"), "").unwrap();
    for (name, files) in REPOSITORIES {
        publish(&home, name, COMMIT, files);
    }
    home
}

/// lum with everything in `home`, and what `publish` put there in place of GitHub. Nothing of this
/// machine's own environment is left: the tests may run in a Tern window, which is not theirs to
/// reload.
fn lum(home: &TempDir) -> Command {
    let mut cmd = Command::cargo_bin("lum").unwrap();
    cmd.env_clear();
    for (name, _) in REPOSITORIES {
        let variable = format!("LUM_DOTFILES_TEST_ARCHIVE_{name}");
        cmd.env(variable, archive(home, name));
    }
    cmd.env("HOME", home.path())
        .env("PATH", home.path().join("bin"))
        .env("HOMEBREW_PREFIX", home.path().join("brew"))
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .env("XDG_DATA_HOME", home.path().join("data"))
        .env("XDG_STATE_HOME", home.path().join("state"))
        .env("MPV_HOME", home.path().join("mpv"))
        .env("TERN_CONFIG_DIR", home.path().join("tern"));
    cmd
}

/// The config folder of an app.
fn app_folder(home: &TempDir, app: &str) -> PathBuf {
    home.path().join(app.trim_end_matches("-config"))
}

/// What lum says when it does it.
fn run(home: &TempDir, args: &[&str]) -> String {
    let output = lum(home).args(args).output().unwrap();
    assert!(output.status.success(), "{args:?}: {output:?}");
    String::from_utf8(output.stdout).unwrap()
}

/// The lines on what an install did.
fn did(said: &str) -> Vec<&str> {
    said.lines().filter(|line| line.starts_with('✓')).collect()
}

/// lum in a Tern window. `sh` stands in for tern: `sh ctl …` runs this file.
fn lum_in_window(home: &TempDir, ctl: &str) -> Command {
    fs::write(home.path().join("ctl"), ctl).unwrap();
    let mut cmd = lum(home);
    cmd.current_dir(home.path())
        .env(
            "PATH",
            format!("{}:/usr/bin:/bin", home.path().join("bin").display()),
        )
        .env("TERN_PANE", "1")
        .env("TERN_EXE", "/bin/sh");
    cmd
}

/// Everything in a folder by its path, with what each file says.
type Tree = BTreeMap<PathBuf, String>;

fn tree(folder: impl AsRef<Path>) -> Tree {
    let folder = folder.as_ref();
    ignore::WalkBuilder::new(folder)
        .standard_filters(false)
        .build()
        .skip(1)
        .map(|entry| {
            let entry = entry.unwrap();
            let path = entry.path();
            let what = if path.is_symlink() {
                format!("a link to {}", fs::read_link(path).unwrap().display())
            } else if path.is_dir() {
                "a folder".to_owned()
            } else {
                fs::read_to_string(path).unwrap()
            };
            (path.strip_prefix(folder).unwrap().to_owned(), what)
        })
        .collect()
}

/// A folder with these files in it, and nothing else.
fn folder_of(files: impl IntoIterator<Item = (PathBuf, String)>) -> Tree {
    let mut tree = Tree::new();
    for (path, text) in files {
        for folder in path.ancestors().skip(1) {
            tree.insert(folder.to_owned(), "a folder".to_owned());
        }
        tree.insert(path, text);
    }
    tree.remove(Path::new(""));
    tree
}

/// The folder of an app after an install: what is in `src/dotfiles/<app>/config`, and mpv's scripts.
fn installed(app: &str) -> Tree {
    let app = app.trim_end_matches("-config");
    let config = format!("{}/src/dotfiles/{app}/config", env!("CARGO_MANIFEST_DIR"));
    let mut files = tree(config);
    files.retain(|_, text| text != "a folder");
    if app == "mpv" {
        let [linux, macos] =
            ["mpv.linux.conf", "mpv.macos.conf"].map(|file| files.remove(Path::new(file)).unwrap());
        let conf = files.get_mut(Path::new("mpv.conf")).unwrap();
        if cfg!(target_os = "macos") {
            conf.push_str(&macos);
            files.remove(Path::new("script-opts/uosc.conf"));
        } else {
            conf.push_str(&linux);
        }
        files.extend(SCRIPTS.map(|(path, text)| (path.into(), text.into())));
    }
    folder_of(files)
}

/// One of the files lum has for an app.
fn a_file(app: &str) -> &'static str {
    match app {
        "mpv" => "input.conf",
        _ => "settings.json",
    }
}

/// What an app keeps in its config folder for itself.
fn state(app: &str) -> Tree {
    let paths: &[&str] = match app {
        "mpv" => &[
            "command_history.txt",
            "scripts/sponsorblock_shared/sponsorblock.txt",
            "watch_history.jsonl",
            "watch_later/0A1B",
        ],
        _ => &[
            ".lock",
            "files.json",
            "sessions/1/log",
            "settings.json.before",
        ],
    };
    folder_of(paths.iter().map(|path| (path.into(), "mine".into())))
}

fn put(file: PathBuf, text: &str) {
    fs::create_dir_all(file.parent().unwrap()).unwrap();
    fs::write(file, text).unwrap();
}

/// A home folder where all that can be in lum's way in the folder of an app is, and the app's own
/// state among it.
fn messy(app: &str) -> TempDir {
    let home = home();
    let (files, folder_link, file_link, empty): (&[&str], _, _, _) = match app {
        "mpv" => (
            &[
                // lum's, with something else in it.
                "mpv.conf",
                "scripts/uosc/main.lua",
                // A folder where lum has a file, and the reverse.
                "input.conf/a",
                "fonts",
                // Not lum's, among lum's or not.
                "scripts/mine.lua",
                "scripts/uosc/lib/mine.lua",
                "shaders/a/b.glsl",
                ".git/config",
            ],
            "script-opts",
            "scripts/thumbfast.lua",
            "script-modules/a/b",
        ),
        _ => (
            &[
                "settings.json",
                "plugins/ssh-colors/window.luau",
                "plugins/ssh-colors/plugin.toml/a",
                "plugins/always-a-tab",
                "plugins/mine/plugin.toml",
                "plugins/ssh-colors/lib/mine.luau",
                "syntaxes/a/b.json",
                "themes/.mine.css",
            ],
            "plugins/drop-into-app",
            "themes/github-light-colorblind.css",
            "plugins/a/b",
        ),
    };
    let folder = app_folder(&home, app);
    let mine = files.iter().map(PathBuf::from);
    let state = state(app).into_iter().filter(|(_, text)| text == "mine");
    for path in mine.chain(state.map(|(path, _)| path)) {
        put(folder.join(path), "mine");
    }
    fs::create_dir_all(folder.join(empty)).unwrap();
    // Behind the links are files with the names of lum's, which are not in the folder.
    let elsewhere = home.path().join("elsewhere");
    for name in ["status_line.conf", "window.luau"] {
        put(elsewhere.join(name), "mine");
    }
    symlink(&elsewhere, folder.join(folder_link)).unwrap();
    symlink(elsewhere.join("window.luau"), folder.join(file_link)).unwrap();
    home
}

fn assert_elsewhere_is_untouched(home: &TempDir) {
    let files = ["status_line.conf", "window.luau"].map(|name| (name.into(), "mine".into()));
    assert_eq!(tree(home.path().join("elsewhere")), Tree::from(files));
}

#[test]
fn an_install_ends_the_same_whatever_was_there() {
    for &app in APPS {
        let home = home();
        run(&home, &["configuration", "install", app]);
        let mut expected = installed(app);
        assert_eq!(tree(app_folder(&home, app)), expected);

        // A link to the very same file, which may change behind lum's back.
        let name = a_file(app);
        let (file, moved) = (app_folder(&home, app).join(name), home.path().join(name));
        fs::rename(&file, &moved).unwrap();
        symlink(&moved, &file).unwrap();
        run(&home, &["configuration", "install", app]);
        assert_eq!(tree(app_folder(&home, app)), expected);

        let home = messy(app);
        run(&home, &["configuration", "install", app]);
        expected.extend(state(app));
        assert_eq!(tree(app_folder(&home, app)), expected);
        assert_elsewhere_is_untouched(&home);
    }
}

#[test]
fn a_second_install_changes_nothing() {
    for &app in APPS {
        let home = home();
        run(&home, &["configuration", "install", app]);
        // The folders' times too, which a file that comes and goes would change.
        let times = || {
            let files = installed(app).into_keys();
            files
                .map(|path| fs::metadata(app_folder(&home, app).join(path)).unwrap())
                .map(|metadata| metadata.modified().unwrap())
                .collect::<Vec<_>>()
        };
        let before = times();
        let said = run(&home, &["configuration", "install", app]);
        assert!(!said.contains('✓') && !said.contains("restart"), "{said}");
        assert_eq!(times(), before);
        assert!(!run(&home, &["configuration", "status", app]).contains("Run `lum"));
    }
}

#[test]
fn every_install_brings_the_newest_scripts() {
    let home = home();
    run(&home, &["configuration", "install", "mpv"]);
    // One file changes, one goes and one is new.
    let newest = [
        ("src/uosc/main.lua", "-- newer"),
        ("src/uosc/elements/bar.lua", "-- bar"),
        ("src/fonts/uosc_icons.otf", "icons"),
        ("src/fonts/uosc_textures.ttf", "textures"),
    ];
    publish(&home, "UOSC", NEWER, &newest);
    // Nothing that lum takes changes.
    let (name, files) = REPOSITORIES[1];
    publish(&home, name, NEWER, files);

    let said = run(&home, &["configuration", "status", "mpv"]);
    assert!(said.starts_with("State:             outdated\n"), "{said}");
    let differs = "settings:          installed\n\
                   uosc:              outdated (newest: 89abcde)\n\
                   thumbfast:         installed (89abcde)\n\
                   gallery-view:      installed (0123456)\n";
    assert!(said.contains(differs), "{said}");
    assert!(
        said.contains("To delete:         scripts/uosc/lib\n"),
        "{said}"
    );

    // A list does not ask GitHub, and an update does.
    assert!(listed(lum(&home), "configuration", "mpv").starts_with("mpv config installed full "));
    let said = run(&home, &["configuration", "update", "mpv"]);
    assert_eq!(
        did(&said),
        [
            "✓ mpv: deleted scripts/uosc/lib",
            "✓ mpv: updated uosc (89abcde)"
        ]
    );
    let mut expected = installed("mpv");
    expected.retain(|path, _| !path.starts_with("scripts/uosc/lib"));
    expected.extend(folder_of([
        ("scripts/uosc/main.lua".into(), "-- newer".into()),
        ("scripts/uosc/elements/bar.lua".into(), "-- bar".into()),
    ]));
    assert_eq!(tree(home.path().join("mpv")), expected);
}

#[test]
fn a_script_cannot_replace_what_an_app_keeps_for_itself() {
    let home = home();
    let id = "sponsorblock_shared/sponsorblock.txt";
    let mut expected = installed("mpv");
    expected.insert(Path::new("scripts").join(id), "mine".into());
    put(home.path().join("mpv/scripts").join(id), "mine");
    let (name, files) = REPOSITORIES[4];
    publish(&home, name, NEWER, &[files, &[(id, "theirs")]].concat());

    run(&home, &["configuration", "install", "mpv"]);
    assert_eq!(tree(home.path().join("mpv")), expected);
    assert_eq!(
        did(&run(&home, &["configuration", "install", "mpv"])),
        [""; 0]
    );
}

#[test]
fn a_dry_run_says_what_an_install_does_and_does_nothing() {
    for &app in APPS {
        let home = messy(app);
        let before = tree(app_folder(&home, app));
        let said = run(&home, &["configuration", "install", app, "--dry-run"]);
        assert_eq!(tree(app_folder(&home, app)), before);

        let would = said.lines().filter_map(|line| {
            let (name, does) = line.strip_prefix("• ")?.split_once(": would ")?;
            let (does, what) = does.split_once(' ')?;
            let did = match does {
                "delete" => "deleted",
                "install" => "installed",
                _ => "updated",
            };
            Some(format!("✓ {name}: {did} {what}"))
        });
        assert_eq!(
            would.collect::<Vec<_>>(),
            did(&run(&home, &["configuration", "install", app]))
        );
    }
}

#[test]
fn everything_that_is_deleted_is_named() {
    for &app in APPS {
        let deleted: &[&str] = match app {
            "mpv" => &[
                ".git",
                "fonts",
                "input.conf",
                "script-modules/a",
                "script-opts",
                "scripts/mine.lua",
                "scripts/thumbfast.lua",
                "scripts/uosc/lib/mine.lua",
                "shaders",
            ],
            _ => &[
                "plugins/a",
                "plugins/always-a-tab",
                "plugins/drop-into-app",
                "plugins/mine",
                "syntaxes",
                "themes/.mine.css",
                "themes/github-light-colorblind.css",
            ],
        };
        let home = messy(app);
        let status = run(&home, &["configuration", "status", app]);
        let (_, named) = status.split_once("To delete:         ").expect(&status);
        let named = named.lines().next().unwrap().split(", ");
        assert!(named.eq(deleted.iter().copied()), "{status}");

        let said = run(&home, &["configuration", "install", app]);
        let deleted_line = format!("✓ {app}: deleted ");
        let named = said
            .lines()
            .filter_map(|line| line.strip_prefix(&deleted_line));
        assert!(named.eq(deleted.iter().copied()), "{said}");
    }
}

#[test]
fn a_download_that_fails_changes_nothing() {
    let home = messy("mpv");
    let before = tree(home.path().join("mpv"));
    let fails = |error: &str| {
        lum(&home)
            .args(["configuration", "install", "mpv"])
            .assert()
            .code(1)
            .stdout("")
            .stderr(contains(error));
        assert_eq!(tree(home.path().join("mpv")), before);
    };

    // The last one, when lum already has the others.
    let (name, files) = REPOSITORIES[4];
    let archive = archive(&home, name);
    let whole = fs::read(&archive).unwrap();
    fs::write(&archive, &whole[..whole.len() / 2]).unwrap();
    fails("failed to unpack po5/mpv_sponsorblock");
    publish(&home, name, NEWER, &files[..1]);
    fails("it has no sponsorblock_shared; upstream may have moved it");
    fs::remove_file(&archive).unwrap();
    fails("MPV_SPONSORBLOCK.tar.gz");
}

#[test]
fn without_the_network_status_says_what_it_can() {
    let home = home();
    run(&home, &["configuration", "install", "mpv"]);
    for (name, _) in REPOSITORIES {
        fs::remove_file(archive(&home, name)).unwrap();
    }
    // It may belong to uosc.
    put(home.path().join("mpv/scripts/uosc/mine.lua"), "-- mine");
    let said = run(&home, &["configuration", "status", "mpv"]);
    assert!(said.starts_with("State:             installed\n"), "{said}");
    let differs = "settings:          installed\n\
                   uosc:              unknown (failed to download ";
    assert!(said.contains(differs), "{said}");
    assert!(
        !said.contains("To delete:") && !said.contains("Run `lum"),
        "{said}"
    );

    // What is not there, and what belongs to nothing, is known all the same.
    fs::remove_file(home.path().join("mpv/scripts/thumbfast.lua")).unwrap();
    assert!(listed(lum(&home), "configuration", "mpv").starts_with("mpv config outdated full "));
    put(home.path().join("mpv/scripts/mine.lua"), "-- mine");
    let said = run(&home, &["configuration", "status", "mpv"]);
    assert!(
        said.contains("thumbfast:         not installed\n"),
        "{said}"
    );
    let hint = "To delete:         scripts/mine.lua\n\
                Run `lum configuration install mpv` to put lum's configuration in place.\n";
    assert!(said.ends_with(hint), "{said}");
}

#[test]
fn status_tells_what_an_install_would_change() {
    let home = home();
    let all_are = |state: &str| {
        for app in APPS {
            let line = listed(lum(&home), "configuration", app);
            assert!(
                line.starts_with(&format!("{app} config {state} full ")),
                "{line}"
            );
        }
    };
    all_are("not installed");
    for &app in APPS {
        run(&home, &["configuration", "install", app]);
    }
    all_are("installed");

    put(home.path().join("mpv/input.conf"), "q quit");
    put(home.path().join("mpv/scripts/uosc/mine.lua"), "-- mine");
    put(home.path().join("mpv/scripts/mine.lua"), "-- mine");
    fs::remove_file(home.path().join("mpv/scripts/thumbfast.lua")).unwrap();
    put(home.path().join("tern/syntaxes/mine.json"), "{}");
    all_are("outdated");
    let said = run(&home, &["configuration", "status", "mpv"]);
    let differs = "settings:          outdated (input.conf)\n\
                   uosc:              installed (0123456)\n\
                   thumbfast:         not installed\n\
                   gallery-view:      installed (0123456)\n";
    assert!(said.contains(differs), "{said}");
    let hint = "To delete:         scripts/mine.lua, scripts/uosc/mine.lua\n\
                Run `lum configuration install mpv` to put lum's configuration in place.\n";
    assert!(said.ends_with(hint), "{said}");
}

#[test]
fn a_setting_lum_does_not_have_is_named_and_never_shown() {
    let home = home();
    let settings = home.path().join("tern/settings.json");
    let text =
        r#"{"zoom": 1.25, "theme": "Dark", "agents": {"custom": [{"env": {"KEY": "secret"}}]}}"#;
    put(settings.clone(), text);

    for args in [
        &["configuration", "status", "tern"][..],
        &["configuration", "install", "tern", "--dry-run"],
    ] {
        let said = run(&home, args);
        for change in [
            r#"  theme: "Dark" -> "Light""#,
            "  zoom: (not shown) -> (unset)",
            "  agents.custom: (not shown) -> (unset)",
        ] {
            assert!(said.contains(change), "{change} in {said}");
        }
        assert!(!said.contains("secret"), "{said}");
    }
    assert!(!run(&home, &["configuration", "install", "tern"]).contains("secret"));
    assert_eq!(tree(home.path().join("tern")), installed("tern"));
}

#[test]
fn settings_count_by_what_they_say_and_not_by_how() {
    let home = home();
    let settings = home.path().join("tern/settings.json");
    run(&home, &["configuration", "install", "tern"]);
    // Tern writes the file its own way.
    let lums: Value = serde_json::from_str(&fs::read_to_string(&settings).unwrap()).unwrap();
    put(settings.clone(), &lums.to_string());
    let said = run(&home, &["configuration", "install", "tern"]);
    assert!(said.contains("• tern: up to date"), "{said}");
    assert_eq!(fs::read_to_string(&settings).unwrap(), lums.to_string());

    for damaged in ["{\"theme\":", "[]", ""] {
        put(settings.clone(), damaged);
        let said = run(&home, &["configuration", "install", "tern"]);
        assert!(said.contains("✓ tern: updated settings"), "{said}");
        assert_eq!(tree(home.path().join("tern")), installed("tern"));
    }
}

#[test]
fn an_uninstall_deletes_the_configuration_whoever_wrote_it() {
    for &app in APPS {
        let home = messy(app);
        run(&home, &["configuration", "uninstall", app]);
        assert_eq!(tree(app_folder(&home, app)), state(app));
        assert_elsewhere_is_untouched(&home);

        let home = self::home();
        run(&home, &["configuration", "install", app]);
        run(&home, &["configuration", "uninstall", app]);
        assert!(!app_folder(&home, app).exists(), "an empty folder goes too");
        assert!(home.path().join("font-installed").exists());
        lum(&home)
            .args(["configuration", "uninstall", app])
            .assert()
            .code(1)
            .stderr(contains(format!("{app}: lum has not installed it")));
    }
}

#[test]
fn an_update_is_for_a_configuration_that_is_lums() {
    for &app in APPS {
        let home = messy(app);
        let before = tree(app_folder(&home, app));
        let line = listed(lum(&home), "configuration", app);
        assert!(
            line.starts_with(&format!("{app} config unmanaged ")),
            "{line}"
        );
        lum(&home)
            .args(["configuration", "update", app])
            .assert()
            .code(1)
            .stderr(contains(format!("{app}: lum has not installed it")));
        assert_eq!(tree(app_folder(&home, app)), before);

        run(&home, &["configuration", "install", app]);
        let lums = tree(app_folder(&home, app));
        put(app_folder(&home, app).join(a_file(app)), "mine");
        run(&home, &["configuration", "update", app]);
        assert_eq!(tree(app_folder(&home, app)), lums);
    }
}

#[test]
fn a_config_folder_that_is_a_link_stays_one() {
    for &app in APPS {
        let home = home();
        let (folder, elsewhere) = (app_folder(&home, app), home.path().join("elsewhere"));
        let mine = match app {
            "tern" => "themes/mine",
            _ => "mine",
        };
        put(elsewhere.join(mine), "mine");
        fs::create_dir_all(folder.parent().unwrap()).unwrap();
        symlink(&elsewhere, &folder).unwrap();

        run(&home, &["configuration", "install", app]);
        assert_eq!(tree(&elsewhere), installed(app));
        run(&home, &["configuration", "uninstall", app]);
        assert_eq!(tree(&elsewhere), Tree::new());
        assert!(folder.is_symlink());
    }
}

#[test]
fn a_folder_with_more_than_the_app_in_it_is_refused() {
    let home = home();
    put(home.path().join("config/fish/config.fish"), "mine");
    symlink(home.path(), home.path().join("link")).unwrap();
    for folder in ["", "config", "config/fish/../..", "link"] {
        for command in ["install", "status", "uninstall"] {
            lum(&home)
                .env("MPV_HOME", home.path().join(folder))
                .args(["configuration", command, "mpv"])
                .assert()
                .code(1)
                .stderr(contains("cannot be the config folder of mpv"));
        }
    }
    assert_eq!(
        tree(home.path().join("config")),
        folder_of([("fish/config.fish".into(), "mine".into())])
    );
}

#[test]
fn a_program_that_is_missing_is_named() {
    let home = home();
    for (args, says) in [
        (
            ["configuration", "install", "mpv"],
            "  ffmpeg is not on PATH; the gallery needs it to make thumbnails; `lum mise install` installs it.\n",
        ),
        (
            ["configuration", "status", "mpv"],
            "ffmpeg:            not found\n",
        ),
    ] {
        lum(&home)
            .args(args)
            .assert()
            .success()
            .stdout(contains(says));
    }
}

#[test]
fn an_app_that_is_not_on_path_is_not_configured() {
    for app in APPS {
        let home = TempDir::new().unwrap();
        let mut expected = format!("{app}: {app} is not on PATH;");
        if *app == "mpv" {
            expected.push_str(if cfg!(target_os = "macos") {
                " `lum homebrew install` installs it."
            } else {
                " install it with your package manager."
            });
        }
        lum(&home)
            .args(["configuration", "install", app])
            .assert()
            .code(1)
            .stderr(contains(expected));
        assert!(!home.path().join(app).exists());
        let line = listed(lum(&home), "configuration", app);
        assert!(
            line.starts_with(&format!("{app} config unavailable full ")),
            "{line}"
        );
        lum(&home)
            .args(["configuration", "status", app])
            .assert()
            .success()
            .stdout(contains(format!(
                "State:             unavailable ({app} is not on PATH;"
            )));
        lum(&home)
            .args(["configuration", "update", app])
            .assert()
            .code(1)
            .stderr(contains(format!(
                "{app}: unavailable ({app} is not on PATH;"
            )));
    }
}

#[test]
fn a_configuration_can_be_removed_without_its_app() {
    for app in APPS {
        let home = home();
        run(&home, &["configuration", "install", app]);
        fs::remove_file(home.path().join("bin").join(app)).unwrap();
        lum(&home)
            .args(["configuration", "uninstall", app])
            .assert()
            .success();
    }
}

#[test]
fn a_font_that_does_not_install_stops_nothing() {
    let home = TempDir::new().unwrap();
    targets(&home);
    fs::write(home.path().join("font-fails"), "").unwrap();
    let said = run(&home, &["configuration", "install", "tern", "--dry-run"]);
    let font = "• tern: would install dmca-sans-serif\n";
    assert!(said.contains(font), "{said}");
    assert!(!home.path().join("tern").exists() && !home.path().join("font-installed").exists());

    let said = run(&home, &["configuration", "install", "tern"]);
    let note = "  dmca-sans-serif did not install, so another font takes its place: ";
    // It comes last: Tern may save a setting while the font downloads.
    let (_, after) = said
        .split_once("✓ tern: installed settings\n")
        .expect(&said);
    assert!(after.contains(note), "{said}");
    assert_eq!(tree(home.path().join("tern")), installed("tern"));
    let calls = fs::read_to_string(home.path().join("mise-calls")).unwrap();
    assert!(
        calls.contains(
            "exec -- fontist install DMCA Sans Serif --location user --update-fontconfig"
        ),
        "{calls}"
    );
    let said = run(&home, &["configuration", "status", "tern"]);
    assert!(said.contains("dmca-sans-serif:   not installed"), "{said}");
    assert!(
        said.contains("Run `lum configuration install tern`"),
        "{said}"
    );

    // The configuration is current, so only the font fails. That is not "up to date".
    let said = run(&home, &["configuration", "install", "tern"]);
    assert!(!said.contains("up to date"), "{said}");
    assert!(said.contains(note), "{said}");
}

#[test]
fn a_write_keeps_the_permissions_of_an_existing_file() {
    use std::os::unix::fs::PermissionsExt;

    let home = home();
    run(&home, &["configuration", "install", "mpv"]);
    let file = home.path().join("mpv/input.conf");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    fs::write(&file, "mine").unwrap();
    run(&home, &["configuration", "install", "mpv"]);
    assert_eq!(
        fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[test]
fn a_new_font_needs_a_restart_of_tern() {
    let home = TempDir::new().unwrap();
    targets(&home);

    lum_in_window(&home, "exit 0")
        .args(["configuration", "install", "tern"])
        .assert()
        .success()
        .stdout(is_match("(?s): installed dmca-sans-serif\n.*run `tern restart`").unwrap());
}

#[test]
fn lum_font_installs_with_fontist_through_mise() {
    let home = TempDir::new().unwrap();
    targets(&home);
    lum(&home).args(["font"]).assert().success();
    assert!(home.path().join("font-installed").exists());
    let calls = fs::read_to_string(home.path().join("mise-calls")).unwrap();
    assert!(
        calls.contains(
            "exec -- fontist install DMCA Sans Serif --location user --update-fontconfig"
        ),
        "{calls}"
    );
}

#[test]
fn lum_font_says_when_mise_is_missing() {
    let home = TempDir::new().unwrap();
    lum(&home).args(["font"]).assert().code(1).stderr(contains(
        "mise is not on PATH; `lum mise install` installs it",
    ));
}

const RELOADED: &str = "  Every open Tern window has reloaded its settings.\n";

#[test]
fn open_tern_windows_take_the_settings_over() {
    let home = home();
    let steps = r#"[ "$1" = --file ] && cat "$2" > steps"#;
    // The second time too: a window may still have the settings from before the first.
    for (command, says, material) in [
        ("install", "✓ tern: installed settings", "solid"),
        ("install", "• tern: up to date", "solid"),
        ("uninstall", "✓ tern: deleted settings.json", "clear"),
    ] {
        lum_in_window(&home, steps)
            .args(["configuration", command, "tern"])
            .assert()
            .success()
            .stdout(contains(says))
            .stdout(contains(RELOADED))
            .stdout(contains("tern restart").not());
        let steps = home.path().join("steps");
        assert_eq!(
            fs::read_to_string(&steps).unwrap(),
            format!("plugins run reload_config\nstyle {material}\n")
        );
        fs::remove_file(steps).unwrap();
    }

    // Neither a dry run nor another app is any of Tern's business.
    for args in [
        &["configuration", "install", "tern", "--dry-run"][..],
        &["configuration", "install", "mpv"],
    ] {
        lum_in_window(&home, steps).args(args).assert().success();
        assert!(!home.path().join("steps").exists());
    }

    lum_in_window(&home, "exit 1")
        .args(["configuration", "install", "tern"])
        .assert()
        .success()
        .stdout(contains(RELOADED).not())
        .stdout(contains("run `tern restart`"));
}

#[test]
fn a_tern_window_out_of_sight_does_not_hold_lum_up() {
    let home = home();
    lum_in_window(&home, "exec sleep 60")
        .args(["configuration", "install", "tern"])
        .timeout(Duration::from_secs(30))
        .assert()
        .success()
        .stdout(contains(RELOADED));
}

#[test]
fn the_config_folder_is_where_the_app_looks() {
    let home = home();
    for &app in APPS {
        let (variable, default) = match app {
            "mpv" => ("MPV_HOME", "config/mpv"),
            _ if cfg!(target_os = "macos") => {
                ("TERN_CONFIG_DIR", "Library/Application Support/Tern")
            }
            _ => ("TERN_CONFIG_DIR", "config/tern"),
        };
        let folder = |path: PathBuf| contains(format!("Config folder:     {}\n", path.display()));
        let status = ["configuration", "status", app];
        lum(&home)
            .args(status)
            .assert()
            .success()
            .stdout(folder(app_folder(&home, app)));
        lum(&home)
            .env_remove(variable)
            .args(status)
            .assert()
            .success()
            .stdout(folder(home.path().join(default)));
    }
}

#[test]
fn a_install_without_names_installs_every_config() {
    let home = home();
    let said = run(&home, &["configuration", "install"]);
    assert!(said.contains("✓ mpv: installed settings"), "{said}");
    assert!(said.contains("✓ tern: installed settings"), "{said}");
    for app in APPS {
        assert!(
            listed(lum(&home), "configuration", app)
                .starts_with(&format!("{app} config installed full ")),
            "{app}"
        );
    }
}

#[test]
fn tern_plugins_are_installed_and_removed_through_tern() {
    let home = home();
    run(&home, &["configuration", "install", "tern"]);
    let calls = fs::read_to_string(home.path().join("tern-calls")).unwrap();
    assert!(calls.contains("plugin list --json"), "{calls}");
    assert_eq!(calls.matches("plugin install ").count(), 4, "{calls}");
    assert!(
        calls
            .lines()
            .any(|line| line.starts_with("plugin install ") && line.ends_with(" --force")),
        "{calls}"
    );

    // An extra plugin is named in status and removed through Tern.
    put(
        home.path().join("tern/plugins/mine/plugin.toml"),
        "schema = 1\nid = \"mine\"\nname = \"Mine\"\nversion = \"1\"\nhost = \"host.luau\"\n",
    );
    put(home.path().join("tern/plugins/mine/host.luau"), "");
    let said = run(&home, &["configuration", "status", "tern"]);
    assert!(said.contains("To delete:         plugins/mine\n"), "{said}");
    assert!(listed(lum(&home), "configuration", "tern").starts_with("tern config outdated full "));

    fs::write(home.path().join("tern-calls"), "").unwrap();
    run(&home, &["configuration", "install", "tern"]);
    let calls = fs::read_to_string(home.path().join("tern-calls")).unwrap();
    assert!(calls.contains("plugin remove mine"), "{calls}");
    assert!(!home.path().join("tern/plugins/mine").exists());
    assert_eq!(tree(home.path().join("tern")), installed("tern"));
}

#[test]
fn a_drifted_or_missing_tern_plugin_is_reinstalled_through_tern() {
    let home = home();
    run(&home, &["configuration", "install", "tern"]);
    put(
        home.path().join("tern/plugins/ssh-colors/window.luau"),
        "mine",
    );
    put(
        home.path().join("tern/plugins/ssh-colors/extra.txt"),
        "mine",
    );
    let said = run(&home, &["configuration", "status", "tern"]);
    assert!(
        said.contains("ssh-colors:")
            && said.contains(
                "outdated (plugins/ssh-colors/extra.txt, plugins/ssh-colors/window.luau)"
            ),
        "{said}"
    );
    assert!(listed(lum(&home), "configuration", "tern").starts_with("tern config outdated full "));

    fs::remove_dir_all(home.path().join("tern/plugins/open-in-vscode")).unwrap();
    assert!(listed(lum(&home), "configuration", "tern").starts_with("tern config outdated full "));

    fs::write(home.path().join("tern-calls"), "").unwrap();
    run(&home, &["configuration", "update", "tern"]);
    let calls = fs::read_to_string(home.path().join("tern-calls")).unwrap();
    assert_eq!(calls.matches("plugin install ").count(), 2, "{calls}");
    assert_eq!(tree(home.path().join("tern")), installed("tern"));
}

#[test]
fn an_old_tern_mark_still_counts_as_lums() {
    let home = home();
    run(&home, &["configuration", "install", "tern"]);
    let theme = home.path().join("tern/themes/github-light-colorblind.css");
    let text = fs::read_to_string(&theme).unwrap();
    let old = text.lines().skip(1).collect::<Vec<_>>().join("\n") + "\n";
    fs::write(&theme, old).unwrap();
    let line = listed(lum(&home), "configuration", "tern");
    assert!(line.starts_with("tern config outdated full "), "{line}");
}

#[test]
fn a_plugins_folder_that_is_a_link_is_replaced_without_touching_its_target() {
    let home = home();
    let elsewhere = home.path().join("elsewhere");
    put(elsewhere.join("mine/plugin.toml"), "mine");
    fs::create_dir_all(home.path().join("tern")).unwrap();
    symlink(&elsewhere, home.path().join("tern/plugins")).unwrap();

    run(&home, &["configuration", "install", "tern"]);
    assert_eq!(
        tree(&elsewhere),
        folder_of([("mine/plugin.toml".into(), "mine".into())])
    );
    assert!(!home.path().join("tern/plugins").is_symlink());
    assert_eq!(tree(home.path().join("tern")), installed("tern"));
}

#[test]
fn uninstalling_tern_removes_its_plugins_through_tern() {
    let home = home();
    run(&home, &["configuration", "install", "tern"]);
    fs::write(home.path().join("tern-calls"), "").unwrap();
    run(&home, &["configuration", "uninstall", "tern"]);
    let calls = fs::read_to_string(home.path().join("tern-calls")).unwrap();
    for plugin in [
        "always-a-tab",
        "drop-into-app",
        "ssh-colors",
        "open-in-vscode",
    ] {
        assert!(
            calls.contains(&format!("plugin remove {plugin}")),
            "{calls}"
        );
    }
    assert!(!home.path().join("tern").exists());
}
