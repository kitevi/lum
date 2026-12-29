//! `homebrew` with exactly the apps and tools on lum's list. See `README.md` and ADR-0053.

use std::{
    env,
    io::Write as _,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use anyhow::{Context, Result, bail};
use tempfile::NamedTempFile;

use crate::{
    apps::run_in_terminal,
    items::{INSTALL, Item, Run, State},
};

pub(crate) struct Homebrew;

const LIST: &str = include_str!("config/Brewfile");

/// As brew.sh has it. The installer says what it is about to do, and asks for the password.
const INSTALLER: &str = r#"
installer=$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh) &&
exec /bin/bash -c "$installer"
"#;

/// Without the types it would also go through what other programs install, such as the App Store.
const CLEANUP: &str = "cleanup --formula --cask --tap";

impl Item for Homebrew {
    fn name(&self) -> &'static str {
        "homebrew"
    }

    fn category(&self) -> &'static str {
        "list"
    }

    fn description(&self) -> &'static str {
        "Apps and tools; any that is not on lum's list is uninstalled"
    }

    fn state(&self) -> Result<State> {
        let Some(brew) = program("brew") else {
            return Ok(State::NotInstalled);
        };
        let check = look(&mut bundle(&brew, &list()?, "check --no-upgrade"))?;
        Ok(if check.status.success() {
            State::Installed
        } else {
            State::Outdated
        })
    }

    fn install(&self, run: &mut Run) -> Result<()> {
        let brew = match program("brew") {
            Some(brew) => brew,
            None if run.dry_run => {
                let all = "Homebrew, and then all of lum's list";
                return run.step(INSTALL, all, || Ok(()));
            }
            None => {
                run.step(INSTALL, "Homebrew", || {
                    let mut installer = Command::new("/bin/bash");
                    run_in_terminal("Homebrew's installer", installer.args(["-c", INSTALLER]))
                })?;
                program("brew").context("Homebrew's installer ended without a `brew`")?
            }
        };
        // brew says itself what it does.
        run.changed = true;
        let list = list()?;
        let (check, install) = if run.update {
            ("check --verbose", "install --upgrade")
        } else {
            ("check --verbose --no-upgrade", "install --no-upgrade")
        };
        if run.dry_run {
            preview(&mut bundle(&brew, &list, check))?;
            return preview(&mut bundle(&brew, &list, CLEANUP));
        }
        let mut analytics = Command::new(&brew);
        run_in_terminal("brew analytics", analytics.args(["analytics", "off"]))?;
        run_in_terminal("brew bundle install", &mut bundle(&brew, &list, install))?;
        // Only once all of the list is there.
        let cleanup = format!("{CLEANUP} --force");
        run_in_terminal("brew bundle cleanup", &mut bundle(&brew, &list, &cleanup))
    }

    fn uninstall(&self, _: &mut Run) -> Result<()> {
        bail!("lum does not uninstall them all; `brew uninstall <name>` removes one")
    }
}

/// The list as a file.
fn list() -> Result<NamedTempFile> {
    let mut list = NamedTempFile::new().context("failed to write the list")?;
    list.write_all(LIST.as_bytes())
        .context("failed to write the list")?;
    Ok(list)
}

/// `brew bundle` with lum's list.
fn bundle(brew: &Path, list: &NamedTempFile, args: &str) -> Command {
    let mut bundle = Command::new(brew);
    bundle.arg("bundle").args(args.split(' '));
    bundle.arg("--file").arg(list.path());
    bundle
}

/// Have `brew` tell something without changing anything. It would update itself first.
fn look(brew: &mut Command) -> Result<Output> {
    let brew = brew.env("HOMEBREW_NO_AUTO_UPDATE", "1").output();
    brew.context("failed to run brew")
}

/// Print what `brew` says is to do, for which it exits with 1.
fn preview(brew: &mut Command) -> Result<()> {
    let output = look(brew)?;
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
