//! The config folders of some apps, each kept exactly as lum has it.

pub(crate) mod catalog;
mod folder;
mod mpv;
pub(crate) mod part;
mod repository;
mod tern;

use std::{collections::BTreeSet, fs, path::PathBuf};

use anyhow::{Result, ensure};
use rayon::prelude::*;

use crate::{
    fonts,
    items::{DELETE, INSTALL, Item, NOT_INSTALLED, Run, State, UPDATE, field},
};
use catalog::App;
use folder::Folder;
use part::{Files, Part, Wanted};

impl Item for App {
    fn name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> &'static str {
        "config"
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn state(&self) -> Result<State> {
        Setup::read(self, false)?.state()
    }

    fn status(&self) -> Result<()> {
        let setup = Setup::read(self, true)?;
        let state = setup.state()?;
        field("State:", &state);
        field("Config folder:", setup.folder.path.display());
        for (program, _) in self.programs {
            let path = which::which(program);
            field(
                &format!("{program}:"),
                path.map_or_else(|_| "not found".into(), |path| path.display().to_string()),
            );
        }
        for (part, there, wanted) in &setup.parts {
            field(&format!("{}:", part.name), describe(there, wanted));
            for change in part.changes(there) {
                println!("  {change}");
            }
        }
        if let Some(font) = &self.font {
            field(&format!("{}:", font.name), font.state()?);
        }
        let extras = setup.extras();
        if !extras.is_empty() {
            field("To delete:", list(&extras));
        }
        if state != State::Installed {
            println!(
                "Run `lum dotfiles install {}` to put lum's setup in place.",
                self.name
            );
        }
        Ok(())
    }

    /// Have the config folder hold lum's configuration and no other.
    fn install(&self, run: &mut Run) -> Result<()> {
        let setup = Setup::read(self, true)?;
        let extras = setup.extras();
        let Setup { folder, parts, .. } = setup;
        // Before anything changes, so that a download that fails changes nothing.
        let parts = parts
            .into_iter()
            .map(|(part, there, wanted)| Ok((part, there, wanted?)))
            .collect::<Result<Vec<_>>>()?;

        for path in extras {
            run.step(DELETE, path.display(), || folder.delete(&path))?;
        }
        for (part, there, wanted) in &parts {
            let differing = wanted.differing(there);
            if differing.is_empty() {
                continue;
            }
            let verb = if there.is_empty() { INSTALL } else { UPDATE };
            let commit = wanted.commit.as_ref();
            let commit = commit.map_or_else(String::new, |commit| format!(" ({commit})"));
            run.step(verb, format!("{}{commit}", part.name), || {
                differing
                    .iter()
                    .try_for_each(|(path, contents)| folder.write(path, contents))
            })?;
            if run.dry_run {
                for change in part.changes(there) {
                    println!("    {change}");
                }
            }
        }

        let mut restart = self.reload(&folder, run)?;
        // Last, since the download can take minutes, and the app may save its settings meanwhile.
        if let Some(font) = &self.font
            && !fonts::installed(font)?
        {
            match run.step(INSTALL, font.name, || fonts::install(font)) {
                Ok(()) => restart = true,
                // The configuration names others after it, so a failed download stops nothing.
                Err(error) => run.note(format!(
                    "{} did not install, so another font takes its place: {error:#}",
                    font.name
                )),
            }
        }
        if restart {
            self.note_restart(run);
        }
        for (program, note) in self.programs {
            if which::which(program).is_err() {
                run.note(format!("{program} is not on PATH; {note}"));
            }
        }
        Ok(())
    }

    /// Delete the configuration, whoever wrote it, for the app's defaults.
    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let folder = Folder::read(self)?;
        let extras = folder.extras(&BTreeSet::new());
        ensure!(!extras.is_empty(), NOT_INSTALLED);
        for path in &extras {
            run.step(DELETE, path.display(), || folder.delete(path))?;
        }
        if !run.dry_run {
            // Refused while something is left in there, which is what lum wants.
            let _ = fs::remove_dir(&folder.path);
        }
        if self.reload(&folder, run)? {
            self.note_restart(run);
        }
        if let Some(font) = &self.font {
            run.note(format!(
                "The font stays; `lum packages uninstall {}` removes it.",
                font.name
            ));
        }
        Ok(())
    }
}

impl App {
    /// Have an app that is running take over what is in its folder, and say whether it needs a
    /// restart for that. Also when nothing changed, since what is running may be older than that.
    fn reload(&self, folder: &Folder, run: &mut Run) -> Result<bool> {
        let Some(running) = self.running.as_ref().filter(|_| !run.dry_run) else {
            return Ok(false);
        };
        if (running.reload)(&folder.path)? {
            run.note(running.reloaded);
            return Ok(false);
        }
        Ok(run.changed)
    }

    fn note_restart(&self, run: &mut Run) {
        if let Some(running) = &self.running {
            run.follow_up(running.restart);
        }
    }
}

/// An app's configuration as it is on this machine, next to what it should be.
struct Setup<'a> {
    app: &'a App,
    folder: Folder,
    /// Each part with its files that are there, and with what it should be unless that could not
    /// be fetched.
    parts: Vec<(&'static Part, Files, Result<Wanted>)>,
}

impl<'a> Setup<'a> {
    /// Without `fetch`, what comes from a repository counts as something that could not be
    /// fetched.
    fn read(app: &'a App, fetch: bool) -> Result<Self> {
        let folder = Folder::read(app)?;
        let parts = app
            .parts
            .par_iter()
            .map(|part| {
                let mut wanted = part.wanted(fetch);
                if let Ok(wanted) = &mut wanted {
                    // Upstream can start to ship a file that the app keeps for itself.
                    wanted.files.retain(|(path, _)| (app.is_config)(path));
                }
                (part, folder.files(part), wanted)
            })
            .collect();
        Ok(Self { app, folder, parts })
    }

    fn state(&self) -> Result<State> {
        let (file, text) = self.app.mark;
        let file = fs::read_to_string(self.folder.path.join(file));
        Ok(if self.folder.is_empty() {
            State::NotInstalled
        } else if !file.is_ok_and(|there| there.contains(text)) {
            State::Unmanaged
        } else if self.differs()? {
            State::Outdated
        } else {
            State::Installed
        })
    }

    /// What of the configuration belongs to no part. Whatever is in the place of a part that could
    /// not be fetched may belong to it.
    fn extras(&self) -> Vec<PathBuf> {
        let mut parts = BTreeSet::new();
        for (_, there, wanted) in &self.parts {
            match wanted {
                Ok(wanted) => parts.extend(wanted.files.iter().map(|(path, _)| path.clone())),
                Err(_) => parts.extend(there.keys().cloned()),
            }
        }
        self.folder.extras(&parts)
    }

    /// Whether an install would change something, as far as lum knows.
    fn differs(&self) -> Result<bool> {
        let parts_differ = self.parts.iter().any(|(_, there, wanted)| match wanted {
            Ok(wanted) => !wanted.differing(there).is_empty(),
            Err(_) => there.is_empty(),
        });
        let has_font = self.app.font.as_ref().map_or(Ok(true), fonts::installed)?;
        Ok(parts_differ || !self.extras().is_empty() || !has_font)
    }
}

/// How a part stands, with what tells more: the commit, or the files of lum's own that differ.
fn describe(there: &Files, wanted: &Result<Wanted>) -> String {
    let wanted = match wanted {
        _ if there.is_empty() => return "not installed".to_owned(),
        Err(error) => return format!("unknown ({error:#})"),
        Ok(wanted) => wanted,
    };
    let differing = wanted.differing(there);
    match &wanted.commit {
        Some(commit) if differing.is_empty() => format!("installed ({commit})"),
        Some(commit) => format!("outdated (newest: {commit})"),
        None if differing.is_empty() => "installed".to_owned(),
        None => format!(
            "outdated ({})",
            list(differing.iter().map(|(path, _)| path))
        ),
    }
}

fn list<'a>(paths: impl IntoIterator<Item = &'a PathBuf>) -> String {
    let paths = paths.into_iter().map(|path| path.display().to_string());
    paths.collect::<Vec<_>>().join(", ")
}
