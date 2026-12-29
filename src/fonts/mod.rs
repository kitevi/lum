pub(crate) mod catalog;
mod install;
mod paths;
mod uninstall;

use anyhow::{Result, ensure};

use crate::items::{DELETE, INSTALL, Item, NOT_INSTALLED, Run, State, field};
use catalog::FontSpec;
pub(crate) use install::install_font as install;

impl Item for FontSpec {
    fn name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> &'static str {
        "font"
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn state(&self) -> Result<State> {
        Ok(if installed(self)? {
            State::Installed
        } else {
            State::NotInstalled
        })
    }

    fn status(&self) -> Result<()> {
        field("State:", self.state()?);
        field("Path:", paths::font_install_dir(self)?.display());
        Ok(())
    }

    /// lum does not know which version is there, so only `--force` replaces it.
    fn install(&self, run: &mut Run) -> Result<()> {
        if !run.force && installed(self)? {
            return Ok(());
        }
        let folder = paths::font_install_dir(self)?;
        run.step(INSTALL, format!("in {}", folder.display()), || {
            install(self)
        })
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        ensure!(installed(self)?, NOT_INSTALLED);
        let folder = paths::font_install_dir(self)?;
        run.step(DELETE, folder.display(), || uninstall::uninstall_font(self))
    }
}

pub(crate) fn installed(font: &FontSpec) -> Result<bool> {
    Ok(paths::font_install_dir(font)?.exists())
}
