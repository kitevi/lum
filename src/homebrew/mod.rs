//! `lum homebrew`: Homebrew with exactly the apps and tools on lum's list. See `README.md` and
//! ADR-0051.

use std::{env, io::Write as _, path::PathBuf, process::Command};

use anyhow::{Context, Result, ensure};
use tempfile::NamedTempFile;

use crate::{apps::run_in_terminal, cli::HomebrewCommand};

const LIST: &str = include_str!("config/Brewfile");

/// As brew.sh has it. The installer says what it is about to do, and asks for the password.
const INSTALLER: &str = r#"
installer=$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh) &&
exec /bin/bash -c "$installer"
"#;

/// Without the types it would also go through what other programs install, such as the App Store.
const CLEANUP: &str = "cleanup --formula --cask --tap";

pub fn run(command: HomebrewCommand) -> Result<()> {
    ensure!(
        cfg!(target_os = "macos"),
        "lum homebrew is only supported on macOS"
    );
    match command {
        HomebrewCommand::Install { dry_run } => install(dry_run),
    }
}

fn install(dry_run: bool) -> Result<()> {
    let brew = match program("brew") {
        Some(brew) => brew,
        None if dry_run => {
            println!("\u{2022} Homebrew: would install, and then all of lum's list");
            return Ok(());
        }
        None => {
            let mut installer = Command::new("/bin/bash");
            run_in_terminal("Homebrew's installer", installer.args(["-c", INSTALLER]))?;
            program("brew").context("Homebrew's installer ended without a `brew`")?
        }
    };
    let mut list = NamedTempFile::new().context("failed to write the list")?;
    list.write_all(LIST.as_bytes())
        .context("failed to write the list")?;
    let bundle = |args: &str| {
        let mut bundle = Command::new(&brew);
        bundle.arg("bundle").args(args.split(' '));
        bundle.arg("--file").arg(list.path());
        bundle
    };

    if dry_run {
        preview(&mut bundle("check --verbose --no-upgrade"))?;
        return preview(&mut bundle(CLEANUP));
    }
    let mut analytics = Command::new(&brew);
    run_in_terminal("brew analytics", analytics.args(["analytics", "off"]))?;
    run_in_terminal("brew bundle install", &mut bundle("install --no-upgrade"))?;
    // Only once all of the list is there.
    let cleanup = format!("{CLEANUP} --force");
    run_in_terminal("brew bundle cleanup", &mut bundle(&cleanup))
}

/// Print what `brew` says is to do, for which it exits with 1.
fn preview(brew: &mut Command) -> Result<()> {
    // It would update itself first.
    let brew = brew.env("HOMEBREW_NO_AUTO_UPDATE", "1").output();
    let output = brew.context("failed to run brew")?;
    for text in [output.stdout, output.stderr] {
        for line in String::from_utf8_lossy(&text).lines() {
            // The `brew` command that would do it, which needs lum's list.
            if !line.starts_with("Run `brew") {
                println!("{line}");
            }
        }
    }
    Ok(())
}

/// A program on `PATH`, or one of Homebrew's, whose folder is not on it before zsh is set up.
pub(crate) fn program(name: &str) -> Option<PathBuf> {
    let prefix = env::var_os("HOMEBREW_PREFIX").unwrap_or_else(|| {
        if cfg!(target_arch = "aarch64") {
            "/opt/homebrew".into()
        } else {
            "/usr/local".into()
        }
    });
    which::which(name)
        .or_else(|_| which::which(PathBuf::from(prefix).join("bin").join(name)))
        .ok()
}
