//! `mise` with exactly the runtimes and command-line tools on lum's list. See `README.md`.

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
};

use anyhow::{Context, Result, ensure};
use serde_json::Value;
use tempfile::TempDir;

use crate::{
    dotfiles::{
        catalog::App,
        part::{Part, Source, built_in},
    },
    items::{INSTALL, Intent, Item, NOT_INSTALLED, Plan, Run, State},
    process::{run_in_terminal, run_tool},
};

pub(crate) struct Mise;

pub(crate) static MISE: Mise = Mise;

/// The list, in a config folder that is as much lum's as those of mpv and Tern.
pub(crate) static CONFIG: App = App {
    name: "mise",
    description: "Runtimes and tools; any that is not on lum's list is uninstalled",
    systems: &["linux", "macos", "windows"],
    target: "mise",
    folder: crate::paths::mise_config_dir,
    // What mise keeps for itself is in its state folder.
    is_config: |_| true,
    parts: &[Part {
        name: "config.toml",
        source: Source::BuiltIn(&[LIST]),
    }],
    mark: (LIST.0, "writes this file anew"),
    old_marks: &[],
    plugins: &[],
    font: None,
    programs: &[("mise", NO_MISE)],
    running: None,
};
const LIST: (&str, &str) = built_in!("config.toml");

const NO_MISE: &str = "mise is not installed; `lum mise install` installs it";

#[cfg(not(windows))]
const INSTALLER: &str = r#"
installer=$(curl -fsSL https://mise.run) &&
exec /bin/sh -c "$installer"
"#;

#[cfg(windows)]
const WINDOWS_INSTALLER: &str = "irm https://mise.run/powershell | iex";

/// `mise` on PATH, in Homebrew's prefix, or where its installer puts it.
pub(crate) fn program() -> Option<PathBuf> {
    crate::homebrew::program("mise").or_else(|| {
        let path = if cfg!(windows) {
            crate::paths::home_path(".local/bin/mise.exe").ok()?
        } else {
            crate::paths::home_path(".local/bin/mise").ok()?
        };
        path.exists().then_some(path)
    })
}

/// The tools named in lum's list, in order.
fn tools() -> Vec<&'static str> {
    let mut in_tools = false;
    let mut tools = Vec::new();
    for line in LIST.1.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_tools = line == "[tools]";
            continue;
        }
        if !in_tools || line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((name, _)) = line.split_once('=') {
            tools.push(name.trim().trim_matches('"'));
        }
    }
    tools
}

pub(crate) fn list() -> Result<()> {
    println!("NAME");
    for tool in tools() {
        println!("{tool}");
    }
    Ok(())
}

pub(crate) fn config() -> Result<()> {
    print!("{}", LIST.1);
    Ok(())
}

#[cfg(not(windows))]
fn install_mise() -> Result<()> {
    let mut command = Command::new("/bin/sh");
    command.args(["-c", INSTALLER]);
    run_in_terminal("mise's installer", &mut command)
}

#[cfg(windows)]
fn install_mise() -> Result<()> {
    let mut command = Command::new("powershell");
    command.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        WINDOWS_INSTALLER,
    ]);
    run_in_terminal("mise's installer", &mut command)
}

impl Item for Mise {
    fn name(&self) -> &'static str {
        CONFIG.name
    }

    fn category(&self) -> &'static str {
        "list"
    }

    fn description(&self) -> &'static str {
        CONFIG.description
    }

    fn state(&self) -> Result<State> {
        let Some(mise) = program() else {
            return Ok(State::NotInstalled);
        };
        let state = CONFIG.state()?;
        if state == State::Installed {
            let work = tempfile::tempdir()?;
            let missing = query(&mise, &work, &["ls", "--global", "--missing", "--json"])?;
            let prunable = query(&mise, &work, &["ls", "--global", "--prunable", "--json"])?;
            if missing || prunable {
                return Ok(State::Outdated);
            }
        }
        Ok(state)
    }

    fn plan(&'static self, intent: Intent, _force: bool) -> Result<Plan> {
        let Some(mise) = program() else {
            let mut plan = Plan::new();
            plan.step(INSTALL, "mise, and then all of lum's list", |run| {
                install_mise()?;
                let _ = program().context("mise's installer ended without a `mise`")?;
                let config = CONFIG.plan(Intent::Install, false)?;
                run.apply(config)?;
                let mise = program().context("mise's installer ended without a `mise`")?;
                run_mise(&mise, &["install", "prune"], "", run)
            });
            return Ok(plan);
        };
        let mut plan = CONFIG.plan(Intent::Install, false)?;
        let config_changed = !plan.is_empty();

        let work = Rc::new(tempfile::tempdir()?);
        let config = if config_changed {
            let dir = tempfile::tempdir()?;
            fs::write(dir.path().join(LIST.0), LIST.1).context("failed to write the list")?;
            Some(Rc::new(dir))
        } else {
            None
        };

        let (install, upgrade, prune) = if config_changed {
            (true, intent == Intent::Update, true)
        } else {
            let missing = query(&mise, &work, &["ls", "--global", "--missing", "--json"])?;
            let prunable = query(&mise, &work, &["ls", "--global", "--prunable", "--json"])?;
            let outdated = if intent == Intent::Update {
                query(&mise, &work, &["ls", "--global", "--outdated", "--json"])?
            } else {
                false
            };
            (missing, outdated, prunable)
        };

        let mut tasks = Vec::new();
        if install {
            tasks.push("install");
        }
        if upgrade {
            tasks.push("upgrade");
        }
        if prune {
            tasks.push("prune");
        }
        for task in tasks {
            let mise = mise.clone();
            let work = Rc::clone(&work);
            let preview_mise = mise.clone();
            let preview_work = Rc::clone(&work);
            let preview_config = config.as_ref().map(Rc::clone);
            plan.quiet_step(
                Some(move |_: &mut Run| {
                    let mut command = Command::new(&preview_mise);
                    command.args([task, "--yes", "--dry-run"]);
                    run_mise_task(&mut command, &preview_work, preview_config.as_deref())
                }),
                move |_: &mut Run| {
                    let mut command = Command::new(&mise);
                    command.args([task, "--yes"]);
                    run_mise_task(&mut command, &work, None)
                },
            );
        }
        Ok(plan)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let mise = program().context(NO_MISE)?;
        // Someone else's list would go too.
        ensure!(CONFIG.state()?.is_lums(), NOT_INSTALLED);
        CONFIG.uninstall(run)?;
        run_mise(&mise, &["prune"], "", run)
    }
}

/// Run one mise task in a folder that is no project, with `config` as its config folder when
/// the list is not the one in the real folder yet.
fn run_mise_task(command: &mut Command, work: &TempDir, config: Option<&TempDir>) -> Result<()> {
    let task = command
        .get_args()
        .next()
        .map(|arg| arg.to_string_lossy().into_owned())
        .unwrap_or_default();
    command
        .current_dir(work.path())
        // As in lum's .zprofile, which on a new machine no shell has read yet.
        .env("NPM_CONFIG_IGNORE_SCRIPTS", "true");
    if let Some(config) = config {
        command.env("MISE_CONFIG_DIR", config.path());
    }
    run_in_terminal(&format!("mise {task}"), command)
}

/// Whether mise's JSON output names anything.
fn query(mise: &Path, work: &TempDir, args: &[&str]) -> Result<bool> {
    let mut command = Command::new(mise);
    let text = run_tool(command.args(args).current_dir(work.path()))?;
    let value: Value = serde_json::from_str(&text)
        .with_context(|| format!("failed to parse mise {} output", args.join(" ")))?;
    Ok(match value {
        Value::Object(map) => !map.is_empty(),
        Value::Null => false,
        _ => true,
    })
}

/// Run mise with `list` as the list, which a dry run may not have put into the config folder.
fn run_mise(mise: &Path, tasks: &[&str], list: &str, run: &mut Run) -> Result<()> {
    // mise also goes by the project it runs in, so it runs in a folder that is none.
    let folder = tempfile::tempdir().context("failed to make a temporary folder")?;
    // It keeps a link to every list it has seen, so lum shows it another one only if it has to.
    let is_elsewhere = run.dry_run && run.changed;
    if is_elsewhere {
        fs::write(folder.path().join(LIST.0), list).context("failed to write the list")?;
    }
    // It says itself what it does.
    run.changed = true;
    for task in tasks {
        let mut mise = Command::new(mise);
        mise.args([task, "--yes"])
            .current_dir(folder.path())
            // As in lum's .zprofile, which on a new machine no shell has read yet.
            .env("NPM_CONFIG_IGNORE_SCRIPTS", "true");
        if run.dry_run {
            mise.arg("--dry-run");
        }
        if is_elsewhere {
            mise.env("MISE_CONFIG_DIR", folder.path());
        }
        run_in_terminal(&format!("mise {task}"), &mut mise)?;
    }
    Ok(())
}
