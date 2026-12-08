mod catalog;
mod source;
mod state;

use std::{
    fs, io,
    path::{Component, Path},
};

use anyhow::{Context, Result, bail};

use crate::{
    apps::{count, describe, field, print_drift, settings},
    cli::MpvCommand,
};
use catalog::{SCRIPTS, SETTINGS, Script};
use state::{HelperState, MpvState, ScriptState};

pub fn run(command: MpvCommand) -> Result<()> {
    match command {
        MpvCommand::Install { force, dry_run } => install_cmd(force, dry_run),
        MpvCommand::Update { force, dry_run } => update_cmd(force, dry_run),
        MpvCommand::Status => status_cmd(),
        MpvCommand::Uninstall => uninstall_cmd(),
        MpvCommand::ConfigPath => {
            println!("{}", crate::paths::mpv_config_dir()?.display());
            Ok(())
        }
    }
}

/// How a script's files stand in the config folder.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Presence {
    Installed,
    /// lum installed it, and some of its files are gone.
    Missing,
    /// Its files are there, and lum did not install them.
    Unmanaged,
    NotInstalled,
}

impl Presence {
    fn label(self) -> &'static str {
        match self {
            Presence::Installed => "installed",
            Presence::Missing => "missing",
            Presence::Unmanaged => "unmanaged",
            Presence::NotInstalled => "not installed",
        }
    }
}

fn presence(script: &Script, dir: &Path, state: &MpvState) -> Presence {
    match state.scripts.get(script.name) {
        Some(entry) if entry.all_files().all(|file| dir.join(file).exists()) => Presence::Installed,
        Some(_) => Presence::Missing,
        None if script.destinations().any(|to| dir.join(to).exists()) => Presence::Unmanaged,
        None => Presence::NotInstalled,
    }
}

fn install_cmd(force: bool, dry_run: bool) -> Result<()> {
    ensure_supported()?;
    let dir = crate::paths::mpv_config_dir()?;
    let mut state = state::load(&dir)?;
    for script in SCRIPTS {
        if let (Presence::Installed, Some(entry)) = (
            presence(script, &dir, &state),
            state.scripts.get(script.name),
        ) {
            println!(
                "\u{2022} {}: already installed ({})",
                script.name,
                short(&entry.commit)
            );
        } else {
            bring_to_newest(script, &dir, &mut state, force, dry_run)?;
        }
    }
    apply_settings(&dir, dry_run)?;
    if which::which("mpv").is_err() {
        println!("Note: mpv is not on PATH; install it with your package manager.");
    }
    if which::which("ffmpeg").is_err() {
        println!("Note: ffmpeg is not on PATH; the gallery needs it to make thumbnails.");
    }
    Ok(())
}

fn update_cmd(force: bool, dry_run: bool) -> Result<()> {
    ensure_supported()?;
    let dir = crate::paths::mpv_config_dir()?;
    let mut state = state::load(&dir)?;
    if SCRIPTS
        .iter()
        .all(|script| !state.scripts.contains_key(script.name))
    {
        bail!(
            "lum has not installed anything in {}; use `lum mpv install` first",
            dir.display()
        );
    }
    for script in SCRIPTS {
        match presence(script, &dir, &state) {
            Presence::Installed | Presence::Missing => {
                bring_to_newest(script, &dir, &mut state, force, dry_run)?;
            }
            Presence::Unmanaged => println!(
                "\u{2022} {}: unmanaged in {}; use `lum mpv install --force` to take over",
                script.name,
                dir.display()
            ),
            Presence::NotInstalled => println!(
                "\u{2022} {}: not installed; use `lum mpv install`",
                script.name
            ),
        }
    }
    apply_settings(&dir, dry_run)
}

fn status_cmd() -> Result<()> {
    let dir = crate::paths::mpv_config_dir()?;
    let state = state::load(&dir)?;
    field("Config folder:", &dir.display().to_string());
    field(
        "mpv:",
        &which::which("mpv").map_or_else(|_| "not found".into(), |path| path.display().to_string()),
    );
    let (mut to_install, mut unmanaged) = (false, false);
    for script in SCRIPTS {
        let presence = presence(script, &dir, &state);
        to_install |= matches!(presence, Presence::NotInstalled | Presence::Missing);
        unmanaged |= presence == Presence::Unmanaged;
        let entry = state.scripts.get(script.name);
        let newest = source::latest_commit(script).map_err(|error| format!("{error:#}"));
        field(
            &format!("{}:", script.name),
            &describe_commit(presence, entry, &newest),
        );
        if let Some((helper, _)) = script.helper_build() {
            let have = entry.and_then(|entry| entry.helper.as_ref());
            let newest =
                source::latest_helper(script, helper).map_err(|error| format!("{error:#}"));
            field("  Helper:", &describe_helper(have, &newest));
        }
    }
    for spec in SETTINGS {
        let status = settings::status(spec, &dir)?;
        field(&format!("{}:", file_name(&status.file)), &describe(&status));
        print_drift(&status, "  ");
    }
    if to_install {
        println!("Run `lum mpv install` to install what is not installed.");
    }
    if unmanaged {
        println!("Run `lum mpv install --force` to replace the files lum did not install.");
    }
    Ok(())
}

fn uninstall_cmd() -> Result<()> {
    let dir = crate::paths::mpv_config_dir()?;
    let mut state = state::load(&dir)?;
    if state.scripts.is_empty() {
        bail!("lum has not installed anything in {}", dir.display());
    }
    for (name, entry) in std::mem::take(&mut state.scripts) {
        remove(&dir, entry.all_files())?;
        println!("\u{2713} Removed {name}");
    }
    state::save(&dir, &mut state)?;
    println!("  Your settings and other files stay in {}", dir.display());
    Ok(())
}

/// Install the newest commit of a script, and the newest release of its helper, in place of
/// what lum installed before. What is current stays as it is.
fn bring_to_newest(
    script: &Script,
    dir: &Path,
    state: &mut MpvState,
    force: bool,
    dry_run: bool,
) -> Result<()> {
    let name = script.name;
    let old = state.scripts.get(name).cloned();
    let commit = source::latest_commit(script)?;
    let helper = match script.helper_build() {
        Some((helper, build)) => Some((helper, build, source::latest_helper(script, helper)?)),
        None => None,
    };
    let repository_kept = old
        .as_ref()
        .filter(|old| old.commit == commit && present(dir, &old.files));
    let helper_kept = helper.as_ref().and_then(|(_, _, release)| {
        old.as_ref()?
            .helper
            .as_ref()
            .filter(|have| have.version == release.version && present(dir, &have.files))
    });
    if repository_kept.is_some() && (helper.is_none() || helper_kept.is_some()) {
        println!("\u{2022} {name}: up to date ({})", short(&commit));
        return Ok(());
    }

    // A dry run fetches too, to find what would stand in the way, but never in the config folder.
    let stage = if dry_run {
        tempfile::tempdir()?
    } else {
        fs::create_dir_all(dir)?;
        tempfile::Builder::new()
            .prefix(".lum-mpv-")
            .tempdir_in(dir)?
    };
    let tree = stage.path().join("tree");
    fs::create_dir(&tree)?;
    let mut fresh = Vec::new();
    let files = match repository_kept {
        Some(old) => old.files.clone(),
        None => {
            let files = source::fetch_repository(script, &commit, stage.path(), &tree)?;
            fresh.extend(files.iter().cloned());
            files
        }
    };
    let helper_state = match (&helper, helper_kept) {
        (Some(_), Some(have)) => Some(have.clone()),
        (Some((helper, build, release)), None) => {
            let file = source::fetch_helper(helper, build, release, stage.path(), &tree)?;
            fresh.push(file.clone());
            Some(HelperState {
                version: release.version.clone(),
                files: vec![file],
            })
        }
        (None, _) => None,
    };
    let entry = ScriptState {
        commit: commit.clone(),
        files,
        helper: helper_state,
    };

    // What lum installed before is lum's to replace. Anything else that is there stays, unless
    // it is already what lum would write.
    let owned: Vec<&str> = old.iter().flat_map(ScriptState::all_files).collect();
    let in_the_way = conflicts(dir, &tree, &fresh, &owned);
    if !in_the_way.is_empty() && !force {
        let (were, differ, them) = match in_the_way.len() {
            1 => ("was", "differs", "it"),
            _ => ("were", "differ", "them"),
        };
        bail!(
            "{name}: {} in {} {were} not installed by lum and {differ} from upstream; use --force to replace {them}",
            list(&in_the_way),
            dir.display(),
        );
    }

    let announce = |done: String, would: String| {
        if dry_run {
            println!("\u{2022} {name}: would {would}");
        } else {
            println!("\u{2713} {done}");
        }
    };
    if repository_kept.is_none() {
        match &old {
            Some(old) if old.commit != commit => announce(
                format!(
                    "Updated {name} {} -> {}",
                    short(&old.commit),
                    short(&commit)
                ),
                format!("update {} -> {}", short(&old.commit), short(&commit)),
            ),
            Some(_) => announce(
                format!("Restored {name} {}", short(&commit)),
                format!("restore {}", short(&commit)),
            ),
            None => announce(
                format!("Installed {name} {}", short(&commit)),
                format!("install {}", short(&commit)),
            ),
        }
    }
    if let (Some((_, _, release)), None) = (&helper, helper_kept) {
        let version = &release.version;
        match old.as_ref().and_then(|old| old.helper.as_ref()) {
            Some(have) if have.version != *version => announce(
                format!("Updated {name} helper {} -> {version}", have.version),
                format!("update its helper {} -> {version}", have.version),
            ),
            Some(_) => announce(
                format!("Restored {name} helper {version}"),
                format!("restore its helper {version}"),
            ),
            None => announce(
                format!("Installed {name} helper {version}"),
                format!("install its helper {version}"),
            ),
        }
    }
    if dry_run {
        return Ok(());
    }

    place(&tree, dir, &fresh)?;
    // Files that an earlier install put there and this one does not.
    let current: Vec<&str> = entry.all_files().collect();
    remove(
        dir,
        owned.iter().copied().filter(|file| !current.contains(file)),
    )?;
    state.scripts.insert(name.to_owned(), entry);
    state::save(dir, state)
}

/// Bring the owned settings of every file to lum's values.
fn apply_settings(dir: &Path, dry_run: bool) -> Result<()> {
    let mut in_sync = true;
    for spec in SETTINGS {
        let status = settings::status(spec, dir)?;
        if status.drift.is_empty() {
            continue;
        }
        in_sync = false;
        let changes = count(status.drift.len(), "setting");
        if dry_run {
            println!(
                "\u{2022} {}: would set {changes} in {}",
                file_name(&status.file),
                status.file.display()
            );
            print_drift(&status, "    ");
        } else {
            settings::apply(&status)?;
            println!("\u{2713} Set {changes} in {}", status.file.display());
        }
    }
    if in_sync {
        println!("\u{2022} settings: in sync");
    }
    Ok(())
}

fn ensure_supported() -> Result<()> {
    match std::env::consts::OS {
        "linux" | "macos" => Ok(()),
        os => bail!("lum mpv supports Linux and macOS, not {os}"),
    }
}

/// Whether every one of `files` is in the config folder.
fn present(dir: &Path, files: &[String]) -> bool {
    files.iter().all(|file| dir.join(file).exists())
}

/// The files of `tree` that lum did not install, are already in the config folder, and
/// are not what it would put there.
fn conflicts(dir: &Path, tree: &Path, files: &[String], owned: &[&str]) -> Vec<String> {
    files
        .iter()
        .filter(|file| !owned.contains(&file.as_str()))
        .filter(|file| fs::symlink_metadata(dir.join(file)).is_ok())
        .filter(|file| {
            let same = fs::read(dir.join(file))
                .ok()
                .zip(fs::read(tree.join(file)).ok())
                .is_some_and(|(there, new)| there == new);
            !same
        })
        .cloned()
        .collect()
}

/// Move the staged files into the config folder, each swapped in with one rename.
fn place(tree: &Path, dir: &Path, files: &[String]) -> Result<()> {
    for file in files {
        let target = dir.join(file);
        if let Some(folder) = target.parent() {
            fs::create_dir_all(folder)?;
        }
        fs::rename(tree.join(file), &target)
            .with_context(|| format!("failed to write {}", target.display()))?;
    }
    Ok(())
}

/// Remove files from the config folder, and the folders that leave empty.
fn remove<'a>(dir: &Path, files: impl IntoIterator<Item = &'a str>) -> Result<()> {
    for file in files {
        let path = Path::new(file);
        if !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            continue;
        }
        match fs::remove_file(dir.join(path)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                return Err(error)
                    .with_context(|| format!("failed to remove {}", dir.join(path).display()));
            }
            _ => {}
        }
        let mut folder = path.parent();
        while let Some(inner) = folder.filter(|inner| !inner.as_os_str().is_empty()) {
            if fs::remove_dir(dir.join(inner)).is_err() {
                break;
            }
            folder = inner.parent();
        }
    }
    Ok(())
}

fn describe_commit(
    presence: Presence,
    entry: Option<&ScriptState>,
    newest: &Result<String, String>,
) -> String {
    let newest_text = match newest {
        Ok(commit) => short(commit).to_owned(),
        Err(error) => format!("unknown ({error})"),
    };
    match entry {
        Some(entry) if newest.as_ref().is_ok_and(|commit| *commit == entry.commit) => {
            format!(
                "{} ({}), up to date",
                presence.label(),
                short(&entry.commit)
            )
        }
        Some(entry) => format!(
            "{} ({}), newest {newest_text}",
            presence.label(),
            short(&entry.commit)
        ),
        None => format!("{}, newest {newest_text}", presence.label()),
    }
}

fn describe_helper(
    have: Option<&HelperState>,
    newest: &Result<source::HelperRelease, String>,
) -> String {
    let newest_text = match newest {
        Ok(release) => release.version.clone(),
        Err(error) => format!("unknown ({error})"),
    };
    match have {
        Some(have)
            if newest
                .as_ref()
                .is_ok_and(|release| release.version == have.version) =>
        {
            format!("{}, up to date", have.version)
        }
        Some(have) => format!("{}, newest {newest_text}", have.version),
        None => format!("not installed, newest {newest_text}"),
    }
}

fn list(files: &[String]) -> String {
    const SHOWN: usize = 3;
    let mut text = files
        .iter()
        .take(SHOWN)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .join(", ");
    if files.len() > SHOWN {
        text.push_str(&format!(", and {} more", files.len() - SHOWN));
    }
    text
}

fn file_name(file: &Path) -> String {
    file.file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The first seven characters of a commit, as Git shows it.
fn short(commit: &str) -> &str {
    commit.get(..7).unwrap_or(commit)
}
