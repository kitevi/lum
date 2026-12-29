//! What lum installs and sets up, each thing by its name, and the commands for all of it:
//! `lum packages` and `lum dotfiles`. See `README.md` and ADR-0053.

use std::{
    fmt::{self, Display},
    path::Path,
    slice,
};

use anyhow::{Context, Result, ensure};
use rayon::prelude::*;

use crate::{
    apps,
    cli::{self, DotfilesCommand, PackagesCommand},
    dotfiles, fonts, homebrew, macos, mise, tools, vscode, zsh,
};

/// Something lum installs or sets up.
pub(crate) trait Item: Sync {
    /// Its name in every command.
    fn name(&self) -> &'static str;

    /// What kind of thing it is. Only `list` shows it.
    fn category(&self) -> &'static str;

    fn description(&self) -> &'static str;

    /// Whether the user has a part in it, which lum leaves alone. What is not shared is all lum's:
    /// an install also replaces, deletes or uninstalls whatever lum did not put there.
    fn is_shared(&self) -> bool {
        false
    }

    /// How it stands, as far as the machine alone tells. `list` does without the network.
    fn state(&self) -> Result<State>;

    /// The version that is installed, for what has versions.
    fn version(&self) -> Result<Option<String>> {
        Ok(None)
    }

    /// Print how it stands and what more there is to know. By default that is what an install
    /// would change.
    fn status(&self) -> Result<()> {
        let state = self.state()?;
        field("State:", &state);
        if matches!(state, State::Unavailable(_)) {
            return Ok(());
        }
        let mut run = Run {
            name: self.name(),
            dry_run: true,
            ..Run::default()
        };
        let done = self.install(&mut run);
        run.end(done)
    }

    /// Install it, or bring what is there up to date.
    fn install(&self, run: &mut Run) -> Result<()>;

    fn uninstall(&self, run: &mut Run) -> Result<()>;
}

/// How an item stands, in the words that every list of lum's uses.
#[derive(PartialEq)]
pub(crate) enum State {
    Installed,
    /// lum installed it, and an update would change something.
    Outdated,
    /// lum installed it, and it is gone.
    Missing,
    /// It is there, and lum did not install it.
    Unmanaged,
    NotInstalled,
    /// It cannot be installed here, for this reason.
    Unavailable(String),
}

impl State {
    fn word(&self) -> &'static str {
        match self {
            Self::Installed => "installed",
            Self::Outdated => "outdated",
            Self::Missing => "missing",
            Self::Unmanaged => "unmanaged",
            Self::NotInstalled => "not installed",
            Self::Unavailable(_) => "unavailable",
        }
    }

    /// Whether lum installed it, which makes it lum's to update.
    pub fn is_lums(&self) -> bool {
        matches!(self, Self::Installed | Self::Outdated | Self::Missing)
    }
}

impl Display for State {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())?;
        if let Self::Unavailable(reason) = self {
            write!(f, " ({reason})")?;
        }
        Ok(())
    }
}

/// The error for something to uninstall or update that is not there, or that is not lum's.
pub(crate) const NOT_INSTALLED: &str = "lum has not installed it";

/// A verb for what `--dry-run` says would be done, and for what was done.
pub(crate) type Verb = (&'static str, &'static str);
pub(crate) const INSTALL: Verb = ("install", "installed");
pub(crate) const UPDATE: Verb = ("update", "updated");
pub(crate) const SET: Verb = ("set", "set");
pub(crate) const DELETE: Verb = ("delete", "deleted");
pub(crate) const UNINSTALL: Verb = ("uninstall", "uninstalled");

/// What one item was asked to do, and what is said about it on the way.
#[derive(Default)]
pub(crate) struct Run {
    name: &'static str,
    /// Replace what lum did not install, and install again what is up to date.
    pub force: bool,
    /// Change nothing, and say what would change.
    pub dry_run: bool,
    /// Bring what lum only has a list of to its newest versions too, which an install does not.
    pub update: bool,
    /// Whether something was changed, or would be.
    pub changed: bool,
    notes: Vec<String>,
}

impl Run {
    /// Do something to the machine and say so.
    pub fn step(
        &mut self,
        (would, did): Verb,
        what: impl Display,
        act: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let line = if self.dry_run {
            format!("\u{2022} {}: would {would} {what}", self.name)
        } else {
            act()?;
            format!("\u{2713} {}: {did} {what}", self.name)
        };
        println!("{}", line.trim_end());
        self.changed = true;
        Ok(())
    }

    /// Bring a program at `path` to its latest release.
    pub fn release(
        &mut self,
        current: Option<&str>,
        latest: &str,
        path: &Path,
        act: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        if !self.dry_run {
            // It can be more than a hundred megabytes.
            println!("\u{2022} {}: downloading {latest}", self.name);
        }
        match current {
            Some(current) => self.step(UPDATE, format!("{current} -> {latest}"), act),
            None => self.step(INSTALL, format!("{latest} in {}", path.display()), act),
        }
    }

    /// Refuse to replace a program at `path` that lum did not install, unless it was forced to.
    pub fn may_replace(&self, path: &Path) -> Result<()> {
        ensure!(
            self.force,
            "{} is there, and lum did not install it; `lum packages install {} --force` replaces it",
            path.display(),
            self.name
        );
        Ok(())
    }

    /// Something to know that is no change. It is said last.
    pub fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    /// What is left for the user to do about what was changed.
    pub fn follow_up(&mut self, note: &str) {
        if self.changed && !self.dry_run {
            self.note(note);
        }
    }

    fn end(self, done: Result<()>) -> Result<()> {
        if done.is_ok() && !self.changed {
            println!("\u{2022} {}: up to date", self.name);
        }
        for note in self.notes {
            println!("  {note}");
        }
        done
    }
}

/// The two groups of commands.
#[derive(Clone, Copy)]
pub(crate) enum Group {
    /// What lum installs itself.
    Packages,
    /// lum's setup for what comes from elsewhere.
    Dotfiles,
}

impl Group {
    /// All that the group has for this machine.
    pub fn items(self) -> Vec<&'static dyn Item> {
        let mut items: Vec<&'static dyn Item> = Vec::new();
        match self {
            Self::Packages => {
                items.push(&vscode::Ctagapult);
                items.extend(apps::catalog::apps().map(|app| app as &dyn Item));
                items.extend(tools::catalog::tools().map(|tool| tool as &dyn Item));
                items.extend(fonts::catalog::CATALOG.iter().map(|font| font as &dyn Item));
            }
            Self::Dotfiles => {
                items.push(&mise::Mise);
                items.extend(dotfiles::catalog::apps().map(|app| app as &dyn Item));
                if !cfg!(windows) {
                    items.push(&zsh::Zsh);
                }
                if cfg!(target_os = "macos") {
                    items.push(&homebrew::Homebrew);
                    items.push(&macos::KEYBOARD);
                    items.push(&macos::MOUSE);
                    if cfg!(target_arch = "aarch64") {
                        items.push(&macos::Rosetta);
                    }
                }
            }
        }
        items.sort_by_key(|item| (item.category(), item.name()));
        items
    }

    /// The items with these names. One lum does not know stops a command before it changes
    /// anything.
    fn named(self, names: &[String]) -> Result<Vec<&'static dyn Item>> {
        let items = self.items();
        names
            .iter()
            .map(|name| {
                let item = items.iter().find(|item| item.name() == name);
                item.copied().ok_or_else(|| {
                    cli::unknown_name("name", name, items.iter().map(|item| item.name()))
                })
            })
            .collect()
    }
}

pub fn run_packages(command: PackagesCommand) -> Result<()> {
    let group = Group::Packages;
    match command {
        PackagesCommand::List => list(group),
        PackagesCommand::Status { name } => status(group, &name),
        PackagesCommand::Install {
            names,
            force,
            dry_run,
        } => install(group, &names, force, dry_run),
        PackagesCommand::Update { names, dry_run } => update(group, &names, dry_run),
        PackagesCommand::Uninstall { names, dry_run } => uninstall(group, &names, dry_run),
    }
}

pub fn run_dotfiles(command: DotfilesCommand) -> Result<()> {
    let group = Group::Dotfiles;
    match command {
        DotfilesCommand::List => list(group),
        DotfilesCommand::Status { name } => status(group, &name),
        DotfilesCommand::Install { names, dry_run } => install(group, &names, false, dry_run),
        DotfilesCommand::Update { names, dry_run } => update(group, &names, dry_run),
        DotfilesCommand::Uninstall { names, dry_run } => uninstall(group, &names, dry_run),
    }
}

/// Do something with each of the `items`, and go on when it fails for one.
fn each(items: &[&'static dyn Item], mut act: impl FnMut(&dyn Item) -> Result<()>) -> Result<()> {
    let mut failed = Vec::new();
    for item in items {
        let Err(error) = act(*item).context(item.name()) else {
            continue;
        };
        if items.len() == 1 {
            return Err(error);
        }
        eprintln!("{error:#}");
        tracing::error!(error = ?error, "one of several failed");
        failed.push(item.name());
    }
    ensure!(failed.is_empty(), "failed: {}", failed.join(", "));
    Ok(())
}

fn list(group: Group) -> Result<()> {
    let column = match group {
        Group::Packages => "VERSION",
        Group::Dotfiles => "OWNERSHIP",
    };
    println!(
        "{:<16} {:<10} {:<14} {column:<10} DESCRIPTION",
        "NAME", "CATEGORY", "STATE"
    );
    let rows: Vec<_> = group
        .items()
        .into_par_iter()
        .map(|item| (item, item.state(), item.version()))
        .collect();
    for (item, state, version) in rows {
        let state = state.as_ref().map_or_else(
            |error| {
                eprintln!("{}: {error:#}", item.name());
                "unknown"
            },
            State::word,
        );
        let version = version.ok().flatten();
        let column = match group {
            Group::Packages => version.as_deref().unwrap_or("-"),
            Group::Dotfiles if item.is_shared() => "partial",
            Group::Dotfiles => "full",
        };
        println!(
            "{:<16} {:<10} {state:<14} {column:<10} {}",
            item.name(),
            item.category(),
            item.description()
        );
    }
    Ok(())
}

fn status(group: Group, name: &String) -> Result<()> {
    each(&group.named(slice::from_ref(name))?, |item| item.status())
}

fn install(group: Group, names: &[String], force: bool, dry_run: bool) -> Result<()> {
    each(&group.named(names)?, |item| {
        let mut run = Run {
            name: item.name(),
            force,
            dry_run,
            ..Run::default()
        };
        let done = item.install(&mut run);
        run.end(done)
    })
}

/// Update what is named, or everything in the group that lum installed.
fn update(group: Group, names: &[String], dry_run: bool) -> Result<()> {
    let everything = names.is_empty();
    let items = if everything {
        group.items()
    } else {
        group.named(names)?
    };
    each(&items, |item| {
        if !item.state()?.is_lums() {
            ensure!(everything, NOT_INSTALLED);
            return Ok(());
        }
        let mut run = Run {
            name: item.name(),
            dry_run,
            update: true,
            ..Run::default()
        };
        let done = item.install(&mut run);
        run.end(done)
    })
}

fn uninstall(group: Group, names: &[String], dry_run: bool) -> Result<()> {
    each(&group.named(names)?, |item| {
        let mut run = Run {
            name: item.name(),
            dry_run,
            ..Run::default()
        };
        let done = item.uninstall(&mut run);
        run.end(done)
    })
}

/// A line of `status`.
pub(crate) fn field(label: &str, value: impl Display) {
    println!("{label:<18} {value}");
}
