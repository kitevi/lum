//! The config folders of some apps, each kept exactly as lum has it.

pub(crate) mod catalog;
mod folder;
mod homebrew;
mod mise;
mod mpv;
mod part;
mod repository;
mod tern;
mod zsh;

use std::{collections::BTreeSet, fs, path::PathBuf};

use anyhow::Result;
use rayon::prelude::*;

use crate::{apps::field, cli::DotfilesCommand, fonts};
use catalog::App;
use folder::Folder;
use part::{Files, Part, Wanted};

pub fn run(command: DotfilesCommand) -> Result<()> {
    match command {
        DotfilesCommand::Install { app, dry_run } => install_cmd(catalog::lookup(&app)?, dry_run),
        DotfilesCommand::Status { app: Some(app) } => status_cmd(catalog::lookup(&app)?),
        DotfilesCommand::Status { app: None } => overview_cmd(),
        DotfilesCommand::Uninstall { app } => uninstall_cmd(catalog::lookup(&app)?),
        DotfilesCommand::ConfigPath { app } => {
            println!("{}", (catalog::lookup(&app)?.folder)()?.display());
            Ok(())
        }
    }
}

/// An app's configuration as it is on this machine, next to what it should be.
struct Setup {
    app: &'static App,
    folder: Folder,
    /// Each part with its files that are there, and with what it should be unless that could not
    /// be fetched.
    parts: Vec<(&'static Part, Files, Result<Wanted>)>,
}

impl Setup {
    fn read(app: &'static App) -> Result<Self> {
        let folder = Folder::read(app)?;
        let parts = app
            .parts
            .par_iter()
            .map(|part| {
                let mut wanted = part.wanted();
                if let Ok(wanted) = &mut wanted {
                    // Upstream can start to ship a file that the app keeps for itself.
                    wanted.files.retain(|(path, _)| (app.is_config)(path));
                }
                (part, folder.files(part), wanted)
            })
            .collect();
        Ok(Self { app, folder, parts })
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
        Ok(parts_differ
            || !self.extras().is_empty()
            || !self.app.font.map_or(Ok(true), fonts::installed)?)
    }
}

fn install_cmd(app: &'static App, dry_run: bool) -> Result<()> {
    let setup = Setup::read(app)?;
    let extras = setup.extras();
    let Setup { folder, parts, .. } = setup;
    // Before anything changes, so that a download that fails changes nothing.
    let parts = parts
        .into_iter()
        .map(|(part, there, wanted)| Ok((part, there, wanted?)))
        .collect::<Result<Vec<_>>>()?;

    let mut changed = !extras.is_empty();
    for path in extras {
        if dry_run {
            println!("\u{2022} {}: would delete", path.display());
        } else {
            folder.delete(&path)?;
            println!("\u{2713} Deleted {}", path.display());
        }
    }
    for (part, there, wanted) in &parts {
        let name = part.name;
        let commit = wanted.commit.as_ref();
        let commit = commit.map_or_else(String::new, |commit| format!(" ({commit})"));
        let differing = wanted.differing(there);
        if differing.is_empty() {
            println!("\u{2022} {name}: up to date{commit}");
            continue;
        }
        changed = true;
        let (done, would) = if there.is_empty() {
            ("Installed", "install")
        } else {
            ("Updated", "update")
        };
        if dry_run {
            println!("\u{2022} {name}: would {would}{commit}");
            for change in part.changes(there) {
                println!("    {change}");
            }
            continue;
        }
        for (path, contents) in differing {
            folder.write(path, contents)?;
        }
        println!("\u{2713} {done} {name}{commit}");
    }

    let mut restart = !dry_run && !reload(app, &folder)? && changed;
    // Last, since the download can take minutes, and the app may save its settings meanwhile.
    if let Some(font) = app.font {
        restart |= install_font(app, font, dry_run)?;
    }
    if restart {
        print_restart(app);
    }
    for (program, note) in app.programs {
        if which::which(program).is_err() {
            println!("Note: {program} is not on PATH; {note}");
        }
    }
    if let Some(then) = app.then.filter(|_| changed && !dry_run) {
        println!("Note: {then}");
    }
    Ok(())
}

/// `status` without a name: every app in a word.
fn overview_cmd() -> Result<()> {
    let mut all_installed = true;
    for app in catalog::apps() {
        let setup = Setup::read(app)?;
        let state = if setup.parts.iter().all(|(_, there, _)| there.is_empty()) {
            "not installed"
        } else if setup.differs()? {
            "outdated"
        } else if setup.parts.iter().any(|(.., wanted)| wanted.is_err()) {
            "unknown"
        } else {
            "installed"
        };
        all_installed &= state == "installed";
        field(&format!("{}:", app.name), state);
    }
    if !all_installed {
        println!("Run `lum dotfiles status <app>` to see more.");
    }
    Ok(())
}

fn status_cmd(app: &'static App) -> Result<()> {
    let setup = Setup::read(app)?;
    field("Config folder:", &setup.folder.path.display().to_string());
    for (program, _) in app.programs {
        let path = which::which(program);
        field(
            &format!("{program}:"),
            &path.map_or_else(|_| "not found".into(), |path| path.display().to_string()),
        );
    }
    for (part, there, wanted) in &setup.parts {
        field(&format!("{}:", part.name), &describe(there, wanted));
        for change in part.changes(there) {
            println!("  {change}");
        }
    }
    if let Some(font) = app.font {
        let installed = fonts::installed(font)?;
        let state = if installed {
            "installed"
        } else {
            "not installed"
        };
        field(&format!("{font}:"), state);
    }
    let extras = setup.extras();
    if !extras.is_empty() {
        field("To delete:", &list(&extras));
    }
    if setup.differs()? {
        println!(
            "Run `lum dotfiles install {}` to put lum's setup in place.",
            app.name
        );
    }
    Ok(())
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

fn uninstall_cmd(app: &'static App) -> Result<()> {
    let folder = Folder::read(app)?;
    let extras = folder.extras(&BTreeSet::new());
    if extras.is_empty() {
        println!("\u{2022} {}: not installed", app.name);
    }
    for path in &extras {
        folder.delete(path)?;
        println!("\u{2713} Deleted {}", path.display());
    }
    // Refused while something is left in there, which is what lum wants.
    let _ = fs::remove_dir(&folder.path);
    if !reload(app, &folder)? && !extras.is_empty() {
        print_restart(app);
    }
    if let Some(font) = app.font {
        println!("  The font stays; `lum fonts uninstall {font}` removes it.");
    }
    Ok(())
}

/// Have an app that is running take over what is in its folder, and say whether it does. Also when
/// nothing changed, since what is running may be older than that.
fn reload(app: &App, folder: &Folder) -> Result<bool> {
    app.running
        .as_ref()
        .map_or(Ok(true), |running| (running.reload)(&folder.path))
}

fn print_restart(app: &App) {
    if let Some(running) = &app.running {
        println!("Note: {}", running.restart);
    }
}

/// Install the font unless it is there, and say whether that was needed. The configuration names
/// others after it, so a failed download stops nothing.
fn install_font(app: &App, font: &str, dry_run: bool) -> Result<bool> {
    if fonts::installed(font)? {
        println!("\u{2022} {font}: already installed");
    } else if dry_run {
        println!("\u{2022} {font}: would install");
    } else if let Err(error) = fonts::install(font) {
        println!(
            "Note: {} will use another font, since {font} did not install: {error:#}",
            app.name
        );
    } else {
        println!("\u{2713} Installed {font}");
        return Ok(true);
    }
    Ok(false)
}
