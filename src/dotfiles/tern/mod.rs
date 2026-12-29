//! Tern's configuration. `config/` holds it, laid out as in Tern's config folder.

use std::{
    env, fs,
    io::Write as _,
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

use anyhow::Result;
use serde_json::Value;
use shared_child::SharedChild;
use tempfile::NamedTempFile;

use super::{
    catalog::{App, Plugin, Running},
    font::Font,
    part::{Part, Source, built_in},
};

pub(super) const DMCA_SANS_SERIF: Font = Font {
    name: "dmca-sans-serif",
    family: "DMCA Sans Serif",
};

pub(super) const TERN: App = App {
    name: "tern",
    description: "Tern, a terminal: settings, a theme, plugins and the font",
    systems: &["linux", "macos", "windows"],
    target: "tern",
    folder: crate::paths::tern_config_dir,
    is_config,
    parts: &[
        Part {
            name: "theme",
            source: Source::BuiltIn(&[built_in!("themes/github-light-colorblind.css")]),
        },
        // After the theme, which it names.
        Part {
            name: "settings",
            source: Source::BuiltIn(&[built_in!("settings.json")]),
        },
    ],
    mark: ("themes/github-light-colorblind.css", "Written by lum"),
    old_marks: &[("plugins/always-a-tab/plugin.toml", "always-a-tab")],
    plugins: PLUGINS,
    font: Some(DMCA_SANS_SERIF),
    programs: &[(
        "tern",
        if cfg!(target_os = "macos") {
            "if it is not installed, `lum homebrew install` installs it."
        } else {
            "if it is not installed, get it from https://stencil.so/tern."
        },
    )],
    running: Some(Running {
        reload,
        reloaded: "Every open Tern window has reloaded its settings.",
        restart: "If Tern is open, run `tern restart` to finish. Programs in it keep running.",
    }),
};

const PLUGINS: &[Plugin] = &[
    Plugin {
        id: "always-a-tab",
        files: &[
            (
                "window.luau",
                include_str!("config/plugins/always-a-tab/window.luau"),
            ),
            (
                "plugin.toml",
                include_str!("config/plugins/always-a-tab/plugin.toml"),
            ),
        ],
    },
    Plugin {
        id: "drop-into-app",
        files: &[
            (
                "host.luau",
                include_str!("config/plugins/drop-into-app/host.luau"),
            ),
            (
                "window.luau",
                include_str!("config/plugins/drop-into-app/window.luau"),
            ),
            (
                "plugin.toml",
                include_str!("config/plugins/drop-into-app/plugin.toml"),
            ),
        ],
    },
    Plugin {
        id: "ssh-colors",
        files: &[
            (
                "window.luau",
                include_str!("config/plugins/ssh-colors/window.luau"),
            ),
            (
                "plugin.toml",
                include_str!("config/plugins/ssh-colors/plugin.toml"),
            ),
        ],
    },
    Plugin {
        id: "open-in-vscode",
        files: &[
            (
                "window.luau",
                include_str!("config/plugins/open-in-vscode/window.luau"),
            ),
            (
                "plugin.toml",
                include_str!("config/plugins/open-in-vscode/plugin.toml"),
            ),
        ],
    },
];

/// What Tern reads as configuration. On macOS its state is in the same folder, and so it is with
/// $TERN_CONFIG_DIR. Plugins are managed through Tern's own command line, so their folder is left
/// to it.
fn is_config(path: &Path) -> bool {
    ["settings.json", "themes", "syntaxes"]
        .iter()
        .any(|name| path.starts_with(name))
}

/// Have every open Tern window take the settings over, and say whether they do. Each keeps its own
/// in memory, and would write those back over lum's with its next change.
///
/// The window lum runs in reads the file again. Then it sets the material it already has, since the
/// other windows follow when one saves. `tern ctl` goes on to that only once the first step has
/// worked, or the window would save its old settings. Most commands that save are answered at the
/// next shell prompt, which does not come while lum runs; `style` is not one of them.
fn reload(folder: &Path) -> Result<bool> {
    let (Some(_), Some(tern)) = (env::var_os("TERN_PANE"), env::var_os("TERN_EXE")) else {
        return Ok(false);
    };
    let settings: Value = fs::read(folder.join("settings.json"))
        .ok()
        .and_then(|text| serde_json::from_slice(&text).ok())
        .unwrap_or_default();
    // Without one Tern's own applies, which is clear.
    let material = settings["material"].as_str().unwrap_or("Clear");
    let mut steps = NamedTempFile::new()?;
    writeln!(
        steps,
        "plugins run reload_config\nstyle {}",
        material.to_lowercase()
    )?;
    let mut ctl = Command::new(tern);
    ctl.args(["ctl", "--file"])
        .arg(steps.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // A window out of sight answers only after lum has ended, so no answer is no failure.
    Ok(SharedChild::spawn(&mut ctl)
        .and_then(|ctl| ctl.wait_timeout(Duration::from_secs(3)))
        .is_ok_and(|ended| ended.is_none_or(|status| status.success())))
}
