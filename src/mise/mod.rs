//! `lum mise`: mise with exactly the runtimes and command-line tools on lum's list. See `README.md`
//! and ADR-0051.

use std::{fs, process::Command};

use anyhow::{Context, Result};

use crate::{
    apps::run_in_terminal,
    cli::MiseCommand,
    dotfiles::{
        self,
        catalog::App,
        part::{Part, Source, built_in},
    },
    homebrew::program,
};

/// The list, in a config folder that is as much lum's as those of `lum dotfiles`.
const MISE: App = App {
    name: "mise",
    description: "mise: runtimes and command-line tools",
    systems: &["linux", "macos", "windows"],
    folder: crate::paths::mise_config_dir,
    // What mise keeps for itself is in its state folder.
    is_config: |_| true,
    parts: &[Part {
        name: "config.toml",
        source: Source::BuiltIn(&[LIST]),
    }],
    font: None,
    programs: &[],
    running: None,
};
const LIST: (&str, &str) = built_in!("config.toml");

pub fn run(command: MiseCommand) -> Result<()> {
    match command {
        MiseCommand::Install { dry_run } => install(dry_run),
    }
}

fn install(dry_run: bool) -> Result<()> {
    let mise = program("mise").context(if cfg!(target_os = "macos") {
        "mise is not installed; `lum homebrew install` installs it"
    } else {
        "mise is not installed; install it with your package manager"
    })?;
    dotfiles::install(&MISE, dry_run)?;

    // mise also goes by the project it runs in, so it runs in a folder that is none.
    let folder = tempfile::tempdir().context("failed to make a temporary folder")?;
    if dry_run {
        fs::write(folder.path().join(LIST.0), LIST.1).context("failed to write the list")?;
    }
    for task in ["install", "prune"] {
        let mut mise = Command::new(&mise);
        mise.args([task, "--yes"])
            .current_dir(folder.path())
            // As in lum's .zprofile, which on a new machine no shell has read yet.
            .env("NPM_CONFIG_IGNORE_SCRIPTS", "true");
        if dry_run {
            // The config folder as it would be, not as it is.
            mise.arg("--dry-run").env("MISE_CONFIG_DIR", folder.path());
        }
        run_in_terminal(&format!("mise {task}"), &mut mise)?;
    }
    Ok(())
}
