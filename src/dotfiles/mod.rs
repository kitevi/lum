//! The config folders of some apps, each kept exactly as lum has it.

pub(crate) mod catalog;
mod folder;
mod font;
mod mpv;
pub(crate) mod part;
mod plugins;
mod repository;
mod tern;

use std::{
    cell::Cell,
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};

use anyhow::{Result, bail, ensure};
use rayon::prelude::*;

use crate::items::{
    DELETE, INSTALL, Intent, Item, NOT_INSTALLED, Plan, Run, State, StepDone, UPDATE, field,
};
use catalog::App;
use folder::Folder;
use part::{Files, Part, Wanted};

/// Install Tern's font with Fontist, through mise.
pub fn install_font() -> Result<()> {
    tern::DMCA_SANS_SERIF.install()
}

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

    fn platform_unavailable(&self) -> Option<String> {
        self.unsupported_platform()
    }

    fn state(&self) -> Result<State> {
        if let Some(reason) = self
            .unsupported_platform()
            .or_else(|| self.missing_target())
        {
            return Ok(State::Unavailable(reason));
        }
        Setup::read(self, false)?.state()
    }

    fn status(&self) -> Result<()> {
        if let Some(reason) = self
            .unsupported_platform()
            .or_else(|| self.missing_target())
        {
            field("State:", State::Unavailable(reason));
            return Ok(());
        }
        let setup = Setup::read(self, true)?;
        let state = setup.state()?;
        field("State:", &state);
        field("Config folder:", setup.folder.path.display());
        for (program, _) in self.programs {
            let path = find_program(program);
            field(
                &format!("{program}:"),
                path.map_or_else(|| "not found".into(), |path| path.display().to_string()),
            );
        }
        for (part, there, wanted) in &setup.parts {
            field(&format!("{}:", part.name), describe(there, wanted));
            for change in part.changes(there) {
                println!("  {change}");
            }
        }
        for (plugin, standing) in &setup.plugins.plugins {
            field(&format!("{}:", plugin.id), standing.describe());
        }
        if let Some(font) = &self.font {
            field(&format!("{}:", font.name), font.status());
        }
        let extras = setup.extras();
        if !extras.is_empty() {
            field("To delete:", list(extras.iter().map(|extra| &extra.path)));
        }
        if state != State::Installed {
            println!(
                "Run `lum configuration install {}` to put lum's configuration in place.",
                self.name
            );
        }
        Ok(())
    }

    /// Have the config folder hold lum's configuration and no other.
    fn plan(&'static self, _intent: Intent, _force: bool) -> Result<Plan> {
        if let Some(reason) = self
            .unsupported_platform()
            .or_else(|| self.missing_target())
        {
            bail!(reason);
        }
        let setup = Setup::read(self, true)?;
        let extras = setup.extras();
        let Setup {
            folder,
            parts,
            plugins: plugin_state,
            ..
        } = setup;
        // Before anything changes, so that a download that fails changes nothing.
        let parts = parts
            .into_iter()
            .map(|(part, there, wanted)| Ok((part, there, wanted?)))
            .collect::<Result<Vec<_>>>()?;

        let mut plan = Plan::new();
        for extra in extras {
            let folder = folder.clone();
            plan.step(DELETE, extra.path.display().to_string(), move |_| {
                plugins::execute_extra(&folder, &extra)
            });
        }
        for (part, there, wanted) in &parts {
            let differing = wanted.differing(there);
            if differing.is_empty() {
                continue;
            }
            let verb = if there.is_empty() { INSTALL } else { UPDATE };
            let commit = wanted.commit.as_ref();
            let commit = commit.map_or_else(String::new, |commit| format!(" ({commit})"));
            let details = part
                .changes(there)
                .into_iter()
                .map(|change| format!("    {change}"))
                .collect();
            let writes: Vec<(PathBuf, Vec<u8>)> = differing
                .iter()
                .map(|(path, contents)| (path.clone(), contents.clone()))
                .collect();
            let folder = folder.clone();
            plan.step_details(verb, format!("{}{commit}", part.name), details, move |_| {
                writes
                    .iter()
                    .try_for_each(|(path, contents)| folder.write(path, contents))
            });
        }
        for (plugin, standing) in &plugin_state.plugins {
            let (verb, differing) = match standing {
                plugins::Standing::Installed => continue,
                plugins::Standing::Outdated(files) => (UPDATE, files.as_slice()),
                plugins::Standing::NotInstalled => (INSTALL, &[][..]),
            };
            let details = differing
                .iter()
                .map(|path| format!("    {}", path.display()))
                .collect();
            let plugin = *plugin;
            plan.step_details(verb, plugin.id, details, move |_| plugins::install(plugin));
        }

        // Last, since the download can take minutes, and the app may save its settings meanwhile.
        let font_installed = Rc::new(Cell::new(false));
        if let Some(font) = self.font
            && !font.installed()
        {
            let installed = Rc::clone(&font_installed);
            plan.step_soft(INSTALL, font.name, move |run| match font.install() {
                Ok(()) => {
                    installed.set(true);
                    Ok(StepDone::Done)
                }
                // The configuration names others after it, so a failed download stops nothing.
                Err(error) => {
                    run.soft_failure(format!(
                        "{} did not install, so another font takes its place: {error:#}",
                        font.name
                    ));
                    Ok(StepDone::Skipped)
                }
            });
        }
        for (program, note) in self.programs {
            if find_program(program).is_none() {
                plan.note(format!("{program} is not on PATH; {note}"));
            }
        }
        let folder = folder.clone();
        plan.after(move |run| {
            let mut restart = self.reload(&folder, run)?;
            if font_installed.get() {
                restart = true;
            }
            if restart {
                self.note_restart(run);
            }
            Ok(())
        });
        Ok(plan)
    }

    /// Delete the configuration, whoever wrote it, for the app's defaults.
    fn uninstall(&self, run: &mut Run) -> Result<()> {
        if let Some(reason) = self.unsupported_platform() {
            bail!(reason);
        }
        let folder = Folder::read(self)?;
        let extras = folder.extras(&BTreeSet::new());
        let plugin_entries = plugins::uninstall_entries(self, &folder)?;
        ensure!(
            !extras.is_empty() || !plugin_entries.is_empty(),
            NOT_INSTALLED
        );
        for path in &extras {
            run.step(DELETE, path.display(), || folder.delete(path))?;
        }
        for extra in &plugin_entries {
            run.step(DELETE, extra.path.display(), || {
                plugins::execute_extra(&folder, extra)
            })?;
        }
        if !run.dry_run {
            // Refused while something is left in there, which is what lum wants.
            let _ = fs::remove_dir(folder.path.join("plugins"));
            let _ = fs::remove_dir(&folder.path);
        }
        if self.reload(&folder, run)? {
            self.note_restart(run);
        }
        if let Some(font) = &self.font
            && font.installed()
        {
            run.note("The font stays.");
        }
        Ok(())
    }
}

impl App {
    /// Why its configuration cannot be installed here, if the app itself is not on `PATH`.
    fn missing_target(&self) -> Option<String> {
        if find_program(self.target).is_some() {
            return None;
        }
        let note = self
            .programs
            .iter()
            .find(|(program, _)| *program == self.target)
            .map_or("install it and try again.", |(_, note)| *note);
        Some(format!("{} is not on PATH; {note}", self.target))
    }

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
    plugins: plugins::State,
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
        let plugins = plugins::read(app, &folder)?;
        Ok(Self {
            app,
            folder,
            parts,
            plugins,
        })
    }

    fn state(&self) -> Result<State> {
        let marked = std::iter::once(self.app.mark)
            .chain(self.app.old_marks.iter().copied())
            .any(|(file, text)| {
                fs::read_to_string(self.folder.path.join(file))
                    .is_ok_and(|there| there.contains(text))
            });
        Ok(if self.folder.is_empty() {
            State::NotInstalled
        } else if !marked {
            State::Unmanaged
        } else if self.differs()? {
            State::Outdated
        } else {
            State::Installed
        })
    }

    /// What of the configuration belongs to no part. Whatever is in the place of a part that could
    /// not be fetched may belong to it.
    fn extras(&self) -> Vec<plugins::Extra> {
        let mut parts = BTreeSet::new();
        for (_, there, wanted) in &self.parts {
            match wanted {
                Ok(wanted) => parts.extend(wanted.files.iter().map(|(path, _)| path.clone())),
                Err(_) => parts.extend(there.keys().cloned()),
            }
        }
        let mut extras: Vec<_> = self
            .folder
            .extras(&parts)
            .into_iter()
            .map(|path| plugins::Extra {
                path,
                action: plugins::Action::Direct,
            })
            .collect();
        extras.extend(self.plugins.extras.iter().cloned());
        extras.sort_by(|one, other| one.path.cmp(&other.path));
        extras
    }

    /// Whether an install would change something, as far as lum knows.
    fn differs(&self) -> Result<bool> {
        let parts_differ = self.parts.iter().any(|(part, there, wanted)| match wanted {
            Ok(wanted) => !wanted.differing(there).is_empty(),
            // Without the network, each path the part maps must at least be there.
            Err(_) => part.paths().iter().any(|path| {
                let path = Path::new(path);
                !there.keys().any(|file| file.starts_with(path))
            }),
        });
        let has_font = self.app.font.as_ref().is_none_or(|font| font.installed());
        Ok(parts_differ || !self.extras().is_empty() || self.plugins.differs() || !has_font)
    }
}

/// A program lum needs, where it may be: PATH, Homebrew, or mise's installer folder.
fn find_program(name: &str) -> Option<std::path::PathBuf> {
    if name == "mise" {
        crate::mise::program()
    } else {
        crate::homebrew::program(name)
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
