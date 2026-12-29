//! `mise` with exactly the runtimes and command-line tools on lum's list. See `README.md` and
//! ADR-0053.

use std::{fs, path::Path, process::Command};

use anyhow::{Context, Result, ensure};

use crate::{
    apps::{run_in_terminal, run_tool},
    dotfiles::{
        catalog::App,
        part::{Part, Source, built_in},
    },
    homebrew::program,
    items::{Item, NOT_INSTALLED, Run, State},
};

pub(crate) struct Mise;

/// The list, in a config folder that is as much lum's as those of mpv and Tern.
pub(crate) const CONFIG: App = App {
    name: "mise",
    description: "Runtimes and tools; any that is not on lum's list is uninstalled",
    systems: &["linux", "macos", "windows"],
    folder: crate::paths::mise_config_dir,
    // What mise keeps for itself is in its state folder.
    is_config: |_| true,
    parts: &[Part {
        name: "config.toml",
        source: Source::BuiltIn(&[LIST]),
    }],
    mark: (LIST.0, "writes this file anew"),
    font: None,
    programs: &[],
    running: None,
};
const LIST: (&str, &str) = built_in!("config.toml");

const NO_MISE: &str = if cfg!(target_os = "macos") {
    "mise is not there; `lum dotfiles install homebrew` installs it"
} else {
    "mise is not there; install it with your package manager"
};

impl Item for Mise {
    fn name(&self) -> &'static str {
        CONFIG.name
    }

    fn category(&self) -> &'static str {
        "list"
    }

    fn description(&self) -> &'static str {
        CONFIG.description
    }

    fn state(&self) -> Result<State> {
        let Some(mise) = program("mise") else {
            return Ok(State::Unavailable(NO_MISE.into()));
        };
        let state = CONFIG.state()?;
        if state == State::Installed {
            // The list is there, and what is on it may not be.
            let folder = tempfile::tempdir()?;
            let missing = ["ls", "--global", "--missing"];
            let mut ls = Command::new(mise);
            if !run_tool(ls.args(missing).current_dir(&folder))?.is_empty() {
                return Ok(State::Outdated);
            }
        }
        Ok(state)
    }

    fn install(&self, run: &mut Run) -> Result<()> {
        let mise = program("mise").context(NO_MISE)?;
        CONFIG.install(run)?;
        let tasks: &[&str] = if run.update {
            &["install", "upgrade", "prune"]
        } else {
            &["install", "prune"]
        };
        run_mise(&mise, tasks, LIST.1, run)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let mise = program("mise").context(NO_MISE)?;
        // Someone else's list would go too.
        ensure!(CONFIG.state()?.is_lums(), NOT_INSTALLED);
        CONFIG.uninstall(run)?;
        run_mise(&mise, &["prune"], "", run)
    }
}

/// Run mise with `list` as the list, which a dry run may not have put into the config folder.
fn run_mise(mise: &Path, tasks: &[&str], list: &str, run: &mut Run) -> Result<()> {
    // mise also goes by the project it runs in, so it runs in a folder that is none.
    let folder = tempfile::tempdir().context("failed to make a temporary folder")?;
    // It keeps a link to every list it has seen, so lum shows it another one only if it has to.
    let is_elsewhere = run.dry_run && run.changed;
    if is_elsewhere {
        fs::write(folder.path().join(LIST.0), list).context("failed to write the list")?;
    }
    // It says itself what it does.
    run.changed = true;
    for task in tasks {
        let mut mise = Command::new(mise);
        mise.args([task, "--yes"])
            .current_dir(folder.path())
            // As in lum's .zprofile, which on a new machine no shell has read yet.
            .env("NPM_CONFIG_IGNORE_SCRIPTS", "true");
        if run.dry_run {
            mise.arg("--dry-run");
        }
        if is_elsewhere {
            mise.env("MISE_CONFIG_DIR", folder.path());
        }
        run_in_terminal(&format!("mise {task}"), &mut mise)?;
    }
    Ok(())
}
