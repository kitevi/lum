//! `homebrew` with exactly what is on lum's list. See `README.md`.

use std::{
    env,
    io::Write as _,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use anyhow::{Context, Result, ensure};
use tempfile::NamedTempFile;

use crate::{
    dotfiles::{
        catalog::App,
        part::{Part, Source, built_in},
    },
    items::{INSTALL, Intent, Item, NOT_INSTALLED, Plan, Run, State},
    process::run_in_terminal,
};

pub(crate) struct Homebrew;

pub(crate) static HOMEBREW: Homebrew = Homebrew;

/// The list, in a config folder that is as much lum's as mise's.
pub(crate) static CONFIG: App = App {
    name: "homebrew",
    description: "Apps and tools; any that is not on lum's list is uninstalled",
    systems: &["linux", "macos"],
    target: "brew",
    folder: crate::paths::homebrew_config_dir,
    // What Homebrew keeps for itself is in its own prefix.
    is_config: |_| true,
    parts: &[Part {
        name: "Brewfile",
        source: Source::BuiltIn(&[LIST]),
    }],
    mark: (LIST.0, "writes this file anew"),
    old_marks: &[],
    plugins: &[],
    font: None,
    programs: &[("brew", "`lum homebrew install` installs it")],
    running: None,
};
const LIST: (&str, &str) = built_in!("Brewfile");

const NO_BREW: &str = "brew is not installed; `lum homebrew install` installs it";

/// As brew.sh has it. The installer says what it is about to do, and asks for the password.
const INSTALLER: &str = r#"
installer=$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh) &&
exec /bin/bash -c "$installer"
"#;

/// Without the types it would also go through what other programs install, such as the App Store.
const CLEANUP: &str = "cleanup --formula --cask --tap";

/// Uninstall leaves Homebrew and its taps in place, and removes the packages.
const UNINSTALL_CLEANUP: &str = "cleanup --formula --cask";

pub(crate) fn list() -> Result<()> {
    println!("{:<8} NAME", "KIND");
    for (kind, name) in entries() {
        println!("{kind:<8} {name}");
    }
    Ok(())
}

pub(crate) fn config() -> Result<()> {
    print!("{}", LIST.1);
    Ok(())
}

/// The entries on lum's list, in the order the Brewfile has them.
fn entries() -> Vec<(&'static str, &'static str)> {
    let mut entries = Vec::new();
    for line in LIST.1.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut words = line.split_whitespace();
        let kind = match words.next() {
            Some("brew") => "formula",
            Some("cask") => "cask",
            Some("tap") => "tap",
            _ => continue,
        };
        let Some(name) = words.next() else {
            continue;
        };
        let name = name.trim_matches(|c| c == '"' || c == ',');
        entries.push((kind, name));
    }
    entries
}

impl Item for Homebrew {
    fn name(&self) -> &'static str {
        CONFIG.name
    }

    fn category(&self) -> &'static str {
        "list"
    }

    fn description(&self) -> &'static str {
        CONFIG.description
    }

    fn platform_unavailable(&self) -> Option<String> {
        (!cfg!(any(target_os = "linux", target_os = "macos")))
            .then(|| "lum homebrew is only supported on macOS and Linux".into())
    }

    fn state(&self) -> Result<State> {
        if let Some(reason) = self.platform_unavailable() {
            return Ok(State::Unavailable(reason));
        }
        let Some(brew) = program("brew") else {
            return Ok(State::NotInstalled);
        };
        let state = CONFIG.state()?;
        if state == State::Installed {
            let list = list_file()?;
            let check = run_bundle(&brew, list.path(), "check --no-upgrade")?;
            let cleanup = run_bundle(&brew, list.path(), CLEANUP)?;
            if !check.status.success() || !cleanup.status.success() {
                return Ok(State::Outdated);
            }
        }
        Ok(state)
    }

    fn plan(&'static self, intent: Intent, _force: bool) -> Result<Plan> {
        let Some(brew) = program("brew") else {
            let mut plan = Plan::new();
            plan.step(INSTALL, "Homebrew, and then all of lum's list", |run| {
                install_homebrew()?;
                let brew =
                    program("brew").context("Homebrew's installer ended without a `brew`")?;
                let config = CONFIG.plan(Intent::Install, false)?;
                run.apply(config)?;
                let config_file = config_file()?;
                let mut analytics = Command::new(&brew);
                run_in_terminal("brew analytics", analytics.args(["analytics", "off"]))?;
                let mut install = bundle(&brew, &config_file, "install --no-upgrade");
                run_in_terminal("brew bundle install", &mut install)?;
                let cleanup = format!("{CLEANUP} --force");
                let mut cleanup = bundle(&brew, &config_file, &cleanup);
                run_in_terminal("brew bundle cleanup", &mut cleanup)
            });
            return Ok(plan);
        };

        let mut plan = CONFIG.plan(Intent::Install, false)?;
        let list = list_file()?;
        let check_args = if intent == Intent::Update {
            "check --verbose"
        } else {
            "check --verbose --no-upgrade"
        };
        let check = run_bundle(&brew, list.path(), check_args)?;
        let cleanup = run_bundle(&brew, list.path(), CLEANUP)?;
        let missing = !check.status.success();
        let extras = !cleanup.status.success();
        if !missing && !extras {
            return Ok(plan);
        }

        let check_lines = preview_lines(check);
        let cleanup_lines = preview_lines(cleanup);
        let config_file = config_file()?;
        let mut analytics = true;
        if missing {
            let brew = brew.clone();
            let install_args = if intent == Intent::Update {
                "install --upgrade"
            } else {
                "install --no-upgrade"
            };
            let run_analytics = analytics;
            analytics = false;
            let config_file = config_file.clone();
            plan.quiet_step(
                Some(move |_: &mut Run| {
                    print_lines(&check_lines);
                    Ok(())
                }),
                move |_: &mut Run| {
                    if run_analytics {
                        let mut analytics = Command::new(&brew);
                        run_in_terminal("brew analytics", analytics.args(["analytics", "off"]))?;
                    }
                    let mut install = bundle(&brew, &config_file, install_args);
                    run_in_terminal("brew bundle install", &mut install)
                },
            );
        }
        if extras {
            let brew = brew.clone();
            let run_analytics = analytics;
            let config_file = config_file.clone();
            plan.quiet_step(
                Some(move |_: &mut Run| {
                    print_lines(&cleanup_lines);
                    Ok(())
                }),
                move |_: &mut Run| {
                    if run_analytics {
                        let mut analytics = Command::new(&brew);
                        run_in_terminal("brew analytics", analytics.args(["analytics", "off"]))?;
                    }
                    let cleanup = format!("{CLEANUP} --force");
                    let mut cleanup = bundle(&brew, &config_file, &cleanup);
                    run_in_terminal("brew bundle cleanup", &mut cleanup)
                },
            );
        }
        Ok(plan)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let brew = program("brew").context(NO_BREW)?;
        // Someone else's list would go too.
        ensure!(CONFIG.state()?.is_lums(), NOT_INSTALLED);
        CONFIG.uninstall(run)?;
        let empty = empty_list()?;
        if run.dry_run {
            let cleanup = run_bundle(&brew, empty.path(), UNINSTALL_CLEANUP)?;
            let lines = preview_lines(cleanup);
            if !lines.is_empty() {
                print_lines(&lines);
            }
            return Ok(());
        }
        let cleanup = format!("{UNINSTALL_CLEANUP} --force");
        let mut cleanup = bundle(&brew, empty.path(), &cleanup);
        run_in_terminal("brew bundle cleanup", &mut cleanup)?;
        run.changed = true;
        Ok(())
    }
}

fn install_homebrew() -> Result<()> {
    let mut installer = Command::new("/bin/bash");
    run_in_terminal("Homebrew's installer", installer.args(["-c", INSTALLER]))
}

/// The Brewfile in lum's config folder.
fn config_file() -> Result<PathBuf> {
    Ok(crate::paths::homebrew_config_dir()?.join(LIST.0))
}

/// The list as a file, for asking brew what it would change.
fn list_file() -> Result<NamedTempFile> {
    let mut list = NamedTempFile::new().context("failed to write the list")?;
    list.write_all(LIST.1.as_bytes())
        .context("failed to write the list")?;
    Ok(list)
}

/// An empty list, for uninstalling everything Homebrew manages.
fn empty_list() -> Result<NamedTempFile> {
    NamedTempFile::new().context("failed to write the list")
}

/// `brew bundle` with a Brewfile.
fn bundle(brew: &Path, file: &Path, args: &str) -> Command {
    let mut bundle = Command::new(brew);
    bundle.arg("bundle").args(args.split(' '));
    bundle.arg("--file").arg(file);
    bundle
}

/// Run one `brew bundle` command without changing anything.
fn run_bundle(brew: &Path, file: &Path, args: &str) -> Result<Output> {
    let mut command = bundle(brew, file, args);
    look(&mut command)
}

/// Have `brew` tell something without changing anything. It would update itself first.
fn look(brew: &mut Command) -> Result<Output> {
    let brew = brew.env("HOMEBREW_NO_AUTO_UPDATE", "1").output();
    brew.context("failed to run brew")
}

/// What `brew` said, without the command that would do it, which needs lum's list.
fn preview_lines(output: Output) -> Vec<String> {
    let mut lines = Vec::new();
    for text in [output.stdout, output.stderr] {
        for line in String::from_utf8_lossy(&text).lines() {
            if !line.starts_with("Run `brew") {
                lines.push(line.to_owned());
            }
        }
    }
    lines
}

fn print_lines(lines: &[String]) {
    for line in lines {
        println!("{line}");
    }
}

/// A program on `PATH`, or one of Homebrew's, whose folder is not on it before zsh is set up.
pub(crate) fn program(name: &str) -> Option<PathBuf> {
    let prefix = env::var_os("HOMEBREW_PREFIX").unwrap_or_else(|| {
        if cfg!(target_os = "linux") {
            "/home/linuxbrew/.linuxbrew".into()
        } else if cfg!(target_arch = "aarch64") {
            "/opt/homebrew".into()
        } else {
            "/usr/local".into()
        }
    });
    which::which(name)
        .or_else(|_| which::which(PathBuf::from(prefix).join("bin").join(name)))
        .ok()
}
