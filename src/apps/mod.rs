pub(crate) mod catalog;
pub(crate) mod install;
mod launcher;
mod package;
mod settings;
mod state;

use std::{
    io,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

use anyhow::{Context, Result, bail, ensure};

use crate::items::{DELETE, Item, NOT_INSTALLED, Run, SET, State, field};
use catalog::{AppSpec, Build};
use settings::SettingsStatus;

impl Item for AppSpec {
    fn name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> &'static str {
        "app"
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn state(&self) -> Result<State> {
        let build = match self.require_build() {
            Ok(build) => build,
            Err(error) => return Ok(State::Unavailable(error.to_string())),
        };
        let status = state::local_status(self, build)?;
        let drifted = settings_status(self, build)?.is_some_and(|there| !there.drift.is_empty());
        Ok(match (status.managed, status.exists) {
            (true, true) if drifted => State::Outdated,
            (true, true) => State::Installed,
            (true, false) => State::Missing,
            (false, true) => State::Unmanaged,
            (false, false) if state::foreign_copies(self, build)?.is_empty() => State::NotInstalled,
            (false, false) => State::Unmanaged,
        })
    }

    fn version(&self) -> Result<Option<String>> {
        let Some(build) = self.build() else {
            return Ok(None);
        };
        let status = state::local_status(self, build)?;
        Ok(status.installed_version().map(str::to_owned))
    }

    fn status(&self) -> Result<()> {
        field("State:", self.state()?);
        let Some(build) = self.build() else {
            return Ok(());
        };
        let status = state::local_status(self, build)?;
        field(
            "Installed version:",
            status.installed_version().unwrap_or("-"),
        );
        let latest = install::resolve_latest(self, build).map_or_else(
            |error| format!("unknown ({error:#})"),
            |artifact| artifact.version,
        );
        field("Latest version:", latest);
        field("Path:", status.path.display());
        if let Some(launcher) = launcher::path(self, &build.package)? {
            field("Launcher:", launcher.display());
        }
        let foreign = state::foreign_copies(self, build)?;
        if !foreign.is_empty() {
            field("Foreign copies:", join_paths(&foreign));
        }
        if let Some(settings) = settings_status(self, build)? {
            field("Settings file:", settings.file.display());
            field(
                "Settings:",
                match settings.drift.len() {
                    0 => "in sync".into(),
                    drifted => format!("{drifted} to apply"),
                },
            );
            print_drift(&settings, "  ");
        }
        Ok(())
    }

    fn install(&self, run: &mut Run) -> Result<()> {
        let build = self.require_build()?;
        let status = state::local_status(self, build)?;
        if status.exists && !status.managed {
            run.may_replace(&status.path)?;
        }
        ensure_no_foreign_copies(self, build)?;
        let artifact = install::resolve_latest(self, build)?;
        let current = status.installed_version();
        if run.force || current != Some(artifact.version.as_str()) {
            if !run.dry_run {
                ensure_not_running(self, build)?;
            }
            let path = state::app_path(self, build)?;
            run.release(current, &artifact.version, &path, || {
                install::install_app(self, build, &artifact)
            })?;
            if let Some(note) = build.note.filter(|_| current.is_none()) {
                run.note(note);
            }
        }
        apply_settings(self, build, run)
    }

    /// Remove the app and its launcher. Its settings and saves stay.
    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let build = self.require_build()?;
        let status = state::local_status(self, build)?;
        ensure!(status.managed, NOT_INSTALLED);
        let settings_file = build
            .settings
            .map(|settings| (settings.file)(&status.path))
            .transpose()?;
        run.step(DELETE, status.path.display(), || {
            ensure_not_running(self, build)?;
            install::uninstall(self, build)
        })?;
        match settings_file {
            Some(file) if file.starts_with(&status.path) => {
                run.note("Its settings are in that folder and go with it.");
            }
            Some(file) => run.note(format!("Its settings stay in {}.", file.display())),
            None => {}
        }
        Ok(())
    }
}

/// The owned settings of a build, read where the app is installed.
fn settings_status(spec: &AppSpec, build: &Build) -> Result<Option<SettingsStatus>> {
    let Some(settings) = build.settings else {
        return Ok(None);
    };
    Ok(Some(settings::status(
        settings,
        &state::app_path(spec, build)?,
    )?))
}

/// Bring the app's owned settings to lum's values.
fn apply_settings(spec: &AppSpec, build: &Build, run: &mut Run) -> Result<()> {
    let Some(status) = settings_status(spec, build)?.filter(|there| !there.drift.is_empty()) else {
        return Ok(());
    };
    let settings = match status.drift.len() {
        1 => "1 setting".into(),
        drifted => format!("{drifted} settings"),
    };
    let what = format!("{settings} in {}", status.file.display());
    run.step(SET, what, || {
        ensure_not_running(spec, build)?;
        settings::apply(&status)
    })?;
    if run.dry_run {
        print_drift(&status, "    ");
    }
    Ok(())
}

/// lum leaves a running app alone: mGBA rewrites its config on every settings
/// change and ROM load, and Windows cannot replace a running program's files.
fn ensure_not_running(spec: &AppSpec, build: &Build) -> Result<()> {
    let name = build.process_name(spec);
    let mut system = sysinfo::System::new().context("failed to list running processes")?;
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    // Linux lists a process under the name it was started by, cut to 15
    // characters: an AppImage started through its AppRun symlink is "AppRun".
    // The executable's own file name is the reliable match.
    let running = system.processes().values().any(|process| {
        process.name().eq_ignore_ascii_case(&name)
            || process
                .exe()
                .and_then(Path::file_name)
                .is_some_and(|file| file.eq_ignore_ascii_case(&name))
    });
    if running {
        bail!("it is running; quit it and try again");
    }
    Ok(())
}

fn ensure_no_foreign_copies(spec: &AppSpec, build: &Build) -> Result<()> {
    let foreign = state::foreign_copies(spec, build)?;
    if foreign.is_empty() {
        return Ok(());
    }
    bail!(
        "{} is there, and lum did not install it; remove it first, since macOS may open either of two copies",
        join_paths(&foreign)
    );
}

/// Run a program quietly and return what it prints, failing with its error output.
pub(crate) fn run_tool(command: &mut Command) -> Result<String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let output = command
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("failed to run {program}"))?;
    if !output.status.success() {
        bail!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Run a program that shows its progress itself, and may ask for a password.
pub(crate) fn run_in_terminal(name: &str, command: &mut Command) -> Result<()> {
    tracing::info!(?command, "running in the terminal");
    let status = command
        .status()
        .with_context(|| format!("failed to run {name}"))?;
    ensure!(status.success(), "{name} failed");
    Ok(())
}

fn remove_file_if_present(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => {
            Err(error).with_context(|| format!("failed to remove {}", path.display()))
        }
        _ => Ok(()),
    }
}

fn print_drift(status: &SettingsStatus, indent: &str) {
    for drift in &status.drift {
        let setting = drift.setting;
        println!(
            "{indent}[{}] {}: {} -> {}",
            setting.section,
            setting.key,
            drift.current.as_deref().unwrap_or("(unset)"),
            drift.wanted
        );
    }
}

fn join_paths(paths: &[PathBuf]) -> String {
    paths
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ")
}
