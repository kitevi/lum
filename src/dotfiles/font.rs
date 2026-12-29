use std::process::{Command, Stdio};

use anyhow::{Context, Result};

use crate::process::run_in_terminal;

/// A font an app's configuration names, installed with Fontist through mise.
#[derive(Clone, Copy)]
pub(crate) struct Font {
    pub(crate) name: &'static str,
    pub(crate) family: &'static str,
}

impl Font {
    /// Whether Fontist finds the font on this machine. Missing mise or Fontist counts as not
    /// installed, since an install can then say what to do.
    pub(crate) fn installed(&self) -> bool {
        let Some(mise) = crate::mise::program() else {
            return false;
        };
        let Ok(work) = tempfile::tempdir() else {
            return false;
        };
        Command::new(mise)
            .args(["exec", "--", "fontist", "status", self.family])
            .current_dir(work.path())
            .env("MISE_AUTO_INSTALL", "false")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    /// Install the font for the current user with Fontist, which mise installs as a gem.
    pub(crate) fn install(&self) -> Result<()> {
        let mise = crate::mise::program()
            .context("mise is not on PATH; `lum mise install` installs it")?;
        let work = tempfile::tempdir().context("failed to make a temporary folder")?;
        let mut command = Command::new(mise);
        command
            .args([
                "exec",
                "--",
                "fontist",
                "install",
                self.family,
                "--location",
                "user",
                "--update-fontconfig",
            ])
            .current_dir(work.path())
            .env("MISE_AUTO_INSTALL", "false");
        run_in_terminal("fontist install", &mut command)
            .with_context(|| "`lum mise install` installs mise and Fontist first")
    }

    pub(crate) fn status(&self) -> String {
        if self.installed() {
            "installed".to_owned()
        } else if crate::mise::program().is_none() {
            "not installed (mise is not on PATH; `lum mise install` installs it)".to_owned()
        } else {
            "not installed".to_owned()
        }
    }
}
