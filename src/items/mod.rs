//! What lum gives VS Code, configures and sets up, each thing by its name, and the commands for
//! all of it: `lum vscode`, `lum configuration` and `lum setup`. See `README.md`.

use std::{
    fmt::{self, Display},
    io::IsTerminal,
};

use anyhow::{Context, Result, bail, ensure};
use inquire::{Confirm, InquireError};
use rayon::prelude::*;

use crate::{
    cli::{self, ConfigurationCommand, HomebrewCommand, MiseCommand, SetupCommand, VscodeCommand},
    dotfiles, homebrew, k1, macos, mise, vscode, zsh,
};

/// Whether lum owns all of something or only a marked part of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Ownership {
    Full,
    Partial,
}

impl Ownership {
    fn word(self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::Partial => "partial",
        }
    }
}

/// Whether a plan installs missing things or only updates what is already there.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Intent {
    Install,
    Update,
}

/// Something lum installs or sets up.
pub(crate) trait Item: Sync + 'static {
    /// Its name in every command.
    fn name(&self) -> &'static str;

    /// What kind of thing it is. Only `list` shows it.
    fn category(&self) -> &'static str;

    fn description(&self) -> &'static str;

    /// Whether lum owns all of it or only a part. What is not shared is all lum's: an install
    /// also replaces, deletes or uninstalls whatever lum did not put there.
    fn ownership(&self) -> Ownership {
        Ownership::Full
    }

    /// Why it cannot run on this platform, if it cannot.
    fn platform_unavailable(&self) -> Option<String> {
        None
    }

    /// Why lum refuses to uninstall it, if it does.
    fn uninstall_refusal(&self) -> Option<&'static str> {
        None
    }

    /// How it stands, as far as the machine alone tells. `list` does without the network.
    fn state(&self) -> Result<State>;

    /// The version that is installed, for what has versions.
    fn version(&self) -> Result<Option<String>> {
        Ok(None)
    }

    /// What an install or update would do, without changing anything.
    fn plan(&'static self, intent: Intent, force: bool) -> Result<Plan>;

    /// Extra lines shown by `status`, after the state and before the plan.
    fn status_details(&self) -> Result<Vec<String>> {
        Ok(Vec::new())
    }

    /// Print how it stands and what an install would change. By default that is the plan.
    fn status(&'static self) -> Result<()> {
        let state = self.state()?;
        field("State:", &state);
        if matches!(state, State::Unavailable(_)) {
            return Ok(());
        }
        for line in self.status_details()? {
            println!("{line}");
        }
        let mut run = Run {
            name: self.name(),
            dry_run: true,
            ..Run::default()
        };
        let done = self
            .plan(Intent::Install, false)
            .and_then(|plan| run.apply(plan));
        run.end(done)
    }

    /// Install it, or bring what is there up to date.
    fn install(&'static self, run: &mut Run) -> Result<()> {
        let plan = self.plan(Intent::Install, run.force)?;
        run.apply(plan)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()>;
}

/// How an item stands, in the words that every list of lum's uses.
#[derive(PartialEq)]
pub(crate) enum State {
    Installed,
    /// lum installed it, and an install would change something locally.
    Outdated,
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
            Self::Unmanaged => "unmanaged",
            Self::NotInstalled => "not installed",
            Self::Unavailable(_) => "unavailable",
        }
    }

    /// Whether lum installed it, which makes it lum's to update.
    pub fn is_lums(&self) -> bool {
        matches!(self, Self::Installed | Self::Outdated)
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

/// Whether a step changed anything.
#[derive(PartialEq, Eq)]
pub(crate) enum StepDone {
    Done,
    Skipped,
}

type RunFn = Box<dyn for<'a> FnOnce(&'a mut Run) -> Result<()>>;
type StepFn = Box<dyn for<'a> FnOnce(&'a mut Run) -> Result<StepDone>>;

/// One thing a plan will do.
pub(crate) struct Step {
    verb: Verb,
    what: String,
    /// Lines printed under the step in a dry run.
    details: Vec<String>,
    /// Manager steps print their own output and no lum line.
    quiet: bool,
    /// What to print in a dry run instead of the lum line. Manager steps use this to run their
    /// own dry run.
    preview: Option<RunFn>,
    /// What to say when this step ran and changed something.
    follow_up: Option<&'static str>,
    act: StepFn,
}

/// What one item will do, and what it says about it.
#[derive(Default)]
pub(crate) struct Plan {
    steps: Vec<Step>,
    notes: Vec<String>,
    follow_ups: Vec<&'static str>,
    after: Option<RunFn>,
}

impl Plan {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a step that always succeeds when run.
    pub fn step<F>(&mut self, verb: Verb, what: impl Into<String>, act: F)
    where
        F: for<'a> FnOnce(&'a mut Run) -> Result<()> + 'static,
    {
        self.steps.push(Step {
            verb,
            what: what.into(),
            details: Vec::new(),
            quiet: false,
            preview: None,
            follow_up: None,
            act: Box::new(move |run| {
                act(run)?;
                Ok(StepDone::Done)
            }),
        });
    }

    /// Add a step that says what to do after it ran.
    pub fn step_follow_up<F>(
        &mut self,
        verb: Verb,
        what: impl Into<String>,
        follow_up: &'static str,
        act: F,
    ) where
        F: FnOnce(&mut Run) -> Result<()> + 'static,
    {
        self.step(verb, what, act);
        if let Some(step) = self.steps.last_mut() {
            step.follow_up = Some(follow_up);
        }
    }

    /// Add a step with lines shown in a dry run.
    pub fn step_details<F>(
        &mut self,
        verb: Verb,
        what: impl Into<String>,
        details: Vec<String>,
        act: F,
    ) where
        F: for<'a> FnOnce(&'a mut Run) -> Result<()> + 'static,
    {
        self.step(verb, what, act);
        if let Some(step) = self.steps.last_mut() {
            step.details = details;
        }
    }

    /// Add a step that can say it did nothing, such as a best-effort font.
    pub fn step_soft<F>(&mut self, verb: Verb, what: impl Into<String>, act: F)
    where
        F: for<'a> FnOnce(&'a mut Run) -> Result<StepDone> + 'static,
    {
        self.steps.push(Step {
            verb,
            what: what.into(),
            details: Vec::new(),
            quiet: false,
            preview: None,
            follow_up: None,
            act: Box::new(act),
        });
    }

    /// Add a step whose program prints its own output, in a dry run too.
    pub fn quiet_step<F, P>(&mut self, preview: Option<P>, act: F)
    where
        F: for<'a> FnOnce(&'a mut Run) -> Result<()> + 'static,
        P: for<'a> FnOnce(&'a mut Run) -> Result<()> + 'static,
    {
        self.steps.push(Step {
            verb: ("", ""),
            what: String::new(),
            details: Vec::new(),
            quiet: true,
            preview: preview.map(|preview| Box::new(preview) as RunFn),
            follow_up: None,
            act: Box::new(move |run| {
                act(run)?;
                Ok(StepDone::Done)
            }),
        });
    }

    /// Something to know that is no change. It is said last.
    pub fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    /// What is left for the user to do about what was changed.
    pub fn follow_up(&mut self, note: &'static str) {
        self.follow_ups.push(note);
    }

    /// Run this after all steps, whether it changed anything or not.
    pub fn after<F>(&mut self, act: F)
    where
        F: for<'a> FnOnce(&'a mut Run) -> Result<()> + 'static,
    {
        self.after = Some(Box::new(act));
    }

    /// Whether the plan has no steps.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

/// What one item was asked to do, and what is said about it on the way.
#[derive(Default)]
pub(crate) struct Run {
    name: &'static str,
    /// Replace what lum did not install, and install again what is up to date.
    pub force: bool,
    /// Change nothing, and say what would change.
    pub dry_run: bool,
    /// Ask before executing the plan.
    pub confirm: bool,
    /// Whether something was changed, or would be.
    pub changed: bool,
    /// Whether the user said no to the plan.
    skipped: bool,
    /// Whether something was tried and did not work, without failing the command.
    pub issue: bool,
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

    /// Print what a plan would do, without consuming it.
    fn preview(&self, plan: &Plan) {
        for step in &plan.steps {
            if step.quiet {
                continue;
            }
            let line = format!(
                "\u{2022} {}: would {} {}",
                self.name,
                step.verb.0,
                step.what.trim_end()
            );
            println!("{}", line.trim_end());
            for detail in &step.details {
                println!("{detail}");
            }
        }
    }

    /// Execute a plan. In a dry run it only says what would be done.
    pub fn apply(&mut self, plan: Plan) -> Result<()> {
        if !self.dry_run && self.confirm && !plan.is_empty() {
            ensure_terminal()?;
            self.preview(&plan);
            if !ask(&format!("Apply {}?", self.name))? {
                self.skipped = true;
                return Ok(());
            }
        }
        for step in plan.steps {
            if self.dry_run {
                if let Some(preview) = step.preview {
                    preview(self)?;
                } else if !step.quiet {
                    let line = format!(
                        "\u{2022} {}: would {} {}",
                        self.name,
                        step.verb.0,
                        step.what.trim_end()
                    );
                    println!("{}", line.trim_end());
                    for detail in step.details {
                        println!("{detail}");
                    }
                }
                self.changed = true;
            } else {
                let done = (step.act)(self)?;
                if done == StepDone::Done {
                    if !step.quiet {
                        let line = format!(
                            "\u{2713} {}: {} {}",
                            self.name,
                            step.verb.1,
                            step.what.trim_end()
                        );
                        println!("{}", line.trim_end());
                    }
                    self.changed = true;
                    if let Some(follow_up) = step.follow_up {
                        self.follow_up(follow_up);
                    }
                }
            }
        }
        if !self.dry_run
            && let Some(after) = plan.after
        {
            after(self)?;
        }
        for note in plan.notes {
            self.note(note);
        }
        for follow_up in plan.follow_ups {
            self.follow_up(follow_up);
        }
        Ok(())
    }

    /// Something to know that is no change. It is said last.
    pub fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    /// Something that was tried and did not work, without failing the command.
    pub fn soft_failure(&mut self, note: impl Into<String>) {
        self.issue = true;
        self.notes.push(note.into());
    }

    /// What is left for the user to do about what was changed.
    pub fn follow_up(&mut self, note: &'static str) {
        if self.changed && !self.dry_run {
            self.note(note);
        }
    }

    fn end(self, done: Result<()>) -> Result<()> {
        if done.is_ok() && self.skipped {
            println!("\u{2022} {}: skipped", self.name);
        } else if done.is_ok() && !self.changed && !self.issue {
            println!("\u{2022} {}: up to date", self.name);
        }
        for note in self.notes {
            println!("  {note}");
        }
        done
    }
}

/// The groups of commands.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Group {
    /// lum's own VS Code extensions.
    Vscode,
    /// lum's app configurations, all of which are lum's.
    Configuration,
    /// lum's setup for what comes from elsewhere.
    Setup,
}

impl Group {
    fn word(self) -> &'static str {
        match self {
            Self::Vscode => "vscode",
            Self::Configuration => "configuration",
            Self::Setup => "setup",
        }
    }

    /// All that the group has.
    pub fn items(self) -> Vec<&'static dyn Item> {
        let mut items: Vec<&'static dyn Item> = Vec::new();
        match self {
            Self::Vscode => {
                items.push(&vscode::CTAGAPULT);
                items.push(&vscode::BLOOD);
            }
            Self::Configuration => {
                items.extend(dotfiles::catalog::apps().map(|app| app as &dyn Item));
            }
            Self::Setup => {
                items.push(&zsh::Zsh);
                items.push(&k1::K1);
                items.push(&macos::KEYBOARD);
                items.push(&macos::MOUSE);
                items.push(&macos::Rosetta);
            }
        }
        items.sort_by_key(|item| (item.category(), item.name()));
        items
    }

    /// The items with these names. One lum does not know stops a command before it changes
    /// anything.
    fn named(self, names: &[String], command: &str) -> Result<Vec<&'static dyn Item>> {
        let items = self.items();
        names
            .iter()
            .map(|name| {
                if let Some(item) = items.iter().find(|item| item.name() == name) {
                    return Ok(*item);
                }
                if name == "mise" {
                    bail!("mise has its own command; use `lum mise {command}`");
                }
                if name == "homebrew" {
                    bail!("homebrew has its own command; use `lum homebrew {command}`");
                }
                for other in [Group::Configuration, Group::Vscode, Group::Setup] {
                    if other != self && other.items().iter().any(|item| item.name() == name) {
                        let group = other.word();
                        bail!("{name} is a {group} item; use `lum {group} {command} {name}`");
                    }
                }
                Err(cli::unknown_name(
                    "name",
                    name,
                    items.iter().map(|item| item.name()),
                ))
            })
            .collect()
    }
}

pub fn run_vscode(command: VscodeCommand) -> Result<()> {
    let group = Group::Vscode;
    match command {
        VscodeCommand::List => list(group),
        VscodeCommand::Status { names } => status(group, &names),
        VscodeCommand::Install {
            names,
            force,
            dry_run,
        } => install(group, &names, force, dry_run, false),
        VscodeCommand::Update { names, dry_run } => update(group, &names, dry_run, false),
        VscodeCommand::Uninstall { names, dry_run } => uninstall(group, &names, dry_run, false),
    }
}

pub fn run_configuration(command: ConfigurationCommand) -> Result<()> {
    let group = Group::Configuration;
    match command {
        ConfigurationCommand::List => list(group),
        ConfigurationCommand::Status { names } => status(group, &names),
        ConfigurationCommand::Install { names, dry_run } => {
            install(group, &names, false, dry_run, false)
        }
        ConfigurationCommand::Update { names, dry_run } => update(group, &names, dry_run, false),
        ConfigurationCommand::Uninstall { names, dry_run } => {
            uninstall(group, &names, dry_run, false)
        }
    }
}

pub fn run_mise(command: MiseCommand) -> Result<()> {
    (|| -> Result<()> {
        match command {
            MiseCommand::List => mise::list(),
            MiseCommand::Config => mise::config(),
            MiseCommand::Status => mise::MISE.status(),
            MiseCommand::Install { dry_run } => install_item(&mise::MISE, false, dry_run, false),
            MiseCommand::Update { dry_run } => {
                let state = mise::MISE.state()?;
                if !state.is_lums() {
                    if let State::Unavailable(reason) = state {
                        bail!("unavailable ({reason})");
                    }
                    bail!(NOT_INSTALLED);
                }
                update_item(&mise::MISE, dry_run, false)
            }
            MiseCommand::Uninstall { dry_run } => uninstall_item(&mise::MISE, dry_run, false),
        }
    })()
    .context("mise")
}

pub fn run_homebrew(command: HomebrewCommand) -> Result<()> {
    if !matches!(command, HomebrewCommand::List | HomebrewCommand::Config)
        && !cfg!(any(target_os = "linux", target_os = "macos"))
    {
        bail!("lum homebrew is only supported on macOS and Linux");
    }
    (|| -> Result<()> {
        match command {
            HomebrewCommand::List => homebrew::list(),
            HomebrewCommand::Config => homebrew::config(),
            HomebrewCommand::Status => homebrew::HOMEBREW.status(),
            HomebrewCommand::Install { dry_run } => {
                install_item(&homebrew::HOMEBREW, false, dry_run, false)
            }
            HomebrewCommand::Update { dry_run } => {
                let state = homebrew::HOMEBREW.state()?;
                if !state.is_lums() {
                    if let State::Unavailable(reason) = state {
                        bail!("unavailable ({reason})");
                    }
                    bail!(NOT_INSTALLED);
                }
                update_item(&homebrew::HOMEBREW, dry_run, false)
            }
            HomebrewCommand::Uninstall { dry_run } => {
                uninstall_item(&homebrew::HOMEBREW, dry_run, false)
            }
        }
    })()
    .context("homebrew")
}

pub fn run_setup(command: SetupCommand) -> Result<()> {
    let group = Group::Setup;
    match command {
        SetupCommand::List => list(group),
        SetupCommand::Status { names } => status(group, &names),
        SetupCommand::Install {
            names,
            dry_run,
            yes,
        } => install(group, &names, false, dry_run, !yes),
        SetupCommand::Update {
            names,
            dry_run,
            yes,
        } => update(group, &names, dry_run, !yes),
        SetupCommand::Uninstall {
            names,
            dry_run,
            yes,
        } => uninstall(group, &names, dry_run, !yes),
    }
}

/// Do something with each of the `items`, and go on when it fails for one.
fn each(
    items: &[&'static dyn Item],
    mut act: impl FnMut(&'static dyn Item) -> Result<()>,
) -> Result<()> {
    let mut failed = Vec::new();
    for &item in items {
        let error = match act(item) {
            Ok(()) => continue,
            Err(error) => error,
        };
        if interrupted(&error) || error.downcast_ref::<NoTerminal>().is_some() {
            return Err(error.context(item.name()));
        }
        let error = error.context(item.name());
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
        Group::Vscode => "VERSION",
        Group::Configuration | Group::Setup => "OWNERSHIP",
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
            Group::Vscode => version.as_deref().unwrap_or("-"),
            Group::Configuration | Group::Setup => item.ownership().word(),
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

fn status(group: Group, names: &[String]) -> Result<()> {
    each(&group.named(names, "status")?, |item| item.status())
}

fn install(
    group: Group,
    names: &[String],
    force: bool,
    dry_run: bool,
    confirm: bool,
) -> Result<()> {
    let everything = names.is_empty();
    if everything {
        ensure!(
            matches!(group, Group::Vscode | Group::Configuration),
            "name at least one thing"
        );
    }
    let items = if everything {
        group.items()
    } else {
        group.named(names, "install")?
    };
    each(&items, |item| {
        if everything && matches!(item.state()?, State::Unavailable(_)) {
            return Ok(());
        }
        install_item(item, force, dry_run, confirm)
    })
}

fn ensure_platform(item: &dyn Item) -> Result<()> {
    if let Some(reason) = item.platform_unavailable() {
        bail!(reason);
    }
    Ok(())
}

fn install_item(item: &'static dyn Item, force: bool, dry_run: bool, confirm: bool) -> Result<()> {
    ensure_platform(item)?;
    let mut run = Run {
        name: item.name(),
        force,
        dry_run,
        confirm,
        ..Run::default()
    };
    let done = item.install(&mut run);
    run.end(done)
}

/// Update what is named, or everything in the group that lum installed.
fn update(group: Group, names: &[String], dry_run: bool, confirm: bool) -> Result<()> {
    let everything = names.is_empty();
    let items = if everything {
        group.items()
    } else {
        group.named(names, "update")?
    };
    each(&items, |item| {
        let state = item.state()?;
        if !state.is_lums() {
            if everything {
                return Ok(());
            }
            if let State::Unavailable(reason) = state {
                bail!("unavailable ({reason})");
            }
            bail!(NOT_INSTALLED);
        }
        update_item(item, dry_run, confirm)
    })
}

fn update_item(item: &'static dyn Item, dry_run: bool, confirm: bool) -> Result<()> {
    ensure_platform(item)?;
    let mut run = Run {
        name: item.name(),
        dry_run,
        confirm,
        ..Run::default()
    };
    let done = item
        .plan(Intent::Update, false)
        .and_then(|plan| run.apply(plan));
    run.end(done)
}

fn uninstall(group: Group, names: &[String], dry_run: bool, confirm: bool) -> Result<()> {
    each(&group.named(names, "uninstall")?, |item| {
        uninstall_item(item, dry_run, confirm)
    })
}

fn uninstall_item(item: &'static dyn Item, dry_run: bool, confirm: bool) -> Result<()> {
    ensure_platform(item)?;
    if let Some(reason) = item.uninstall_refusal() {
        bail!("{reason}");
    }
    if confirm && !dry_run {
        ensure_terminal()?;
        let mut preview = Run {
            name: item.name(),
            dry_run: true,
            ..Run::default()
        };
        let done = item.uninstall(&mut preview);
        preview.end(done)?;
        if !ask(&format!("Uninstall {}?", item.name()))? {
            println!("\u{2022} {}: skipped", item.name());
            return Ok(());
        }
    }
    let mut run = Run {
        name: item.name(),
        dry_run,
        ..Run::default()
    };
    let done = item.uninstall(&mut run);
    run.end(done)
}

/// A line of `status`.
pub(crate) fn field(label: &str, value: impl Display) {
    println!("{label:<18} {value}");
}

/// The command needs a terminal to ask in, and there is none.
#[derive(Debug)]
struct NoTerminal;

impl Display for NoTerminal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(
            "lum setup asks before it changes anything and needs a terminal to ask in;              pass --yes to skip the question or --dry-run to see what would change",
        )
    }
}

impl std::error::Error for NoTerminal {}

fn ensure_terminal() -> Result<()> {
    if std::io::stdin().is_terminal() {
        Ok(())
    } else {
        Err(NoTerminal.into())
    }
}

/// Asks a yes/no question, no by default. Esc answers no.
fn ask(question: &str) -> Result<bool> {
    ensure_terminal()?;
    match Confirm::new(question).with_default(false).prompt() {
        Ok(yes) => Ok(yes),
        // Esc answers no.
        Err(InquireError::OperationCanceled) => Ok(false),
        Err(InquireError::NotTTY) => Err(NoTerminal.into()),
        Err(error) => Err(error.into()),
    }
}

/// Whether the user pressed Ctrl-C at a question.
fn interrupted(error: &anyhow::Error) -> bool {
    matches!(
        error.downcast_ref::<InquireError>(),
        Some(InquireError::OperationInterrupted)
    )
}
