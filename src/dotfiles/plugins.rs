//! Plugins that an app's own command line installs and removes.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result};
use serde::Deserialize;

use super::{
    catalog::{App, Plugin},
    find_program,
    folder::Folder,
};
use crate::process::run_tool;

#[derive(Deserialize)]
struct Catalog {
    #[serde(default)]
    plugins: Vec<CatalogPlugin>,
}

#[derive(Deserialize)]
struct CatalogPlugin {
    id: String,
}

#[derive(Clone)]
pub(super) enum Action {
    /// Remove a plugin folder through `tern plugin remove`.
    Tern(String),
    /// Delete a stray file, link or blocked folder directly.
    Direct,
}

#[derive(Clone)]
pub(super) struct Extra {
    pub path: PathBuf,
    pub action: Action,
}

pub(super) enum Standing {
    Installed,
    Outdated(Vec<PathBuf>),
    NotInstalled,
}

impl Standing {
    pub fn describe(&self) -> String {
        match self {
            Self::Installed => "installed".to_owned(),
            Self::NotInstalled => "not installed".to_owned(),
            Self::Outdated(files) if files.is_empty() => "outdated".to_owned(),
            Self::Outdated(files) => {
                let files: Vec<_> = files
                    .iter()
                    .map(|path| path.display().to_string())
                    .collect();
                format!("outdated ({})", files.join(", "))
            }
        }
    }
}

#[derive(Default)]
pub(super) struct State {
    pub plugins: Vec<(&'static Plugin, Standing)>,
    pub extras: Vec<Extra>,
}

impl State {
    pub fn differs(&self) -> bool {
        !self.extras.is_empty()
            || self
                .plugins
                .iter()
                .any(|(_, standing)| !matches!(standing, Standing::Installed))
    }
}

/// Read the plugins that Tern has and the ones its plugins folder should have.
pub(super) fn read(app: &App, folder: &Folder) -> Result<State> {
    if app.plugins.is_empty() {
        return Ok(State::default());
    }

    let plugins_dir = folder.path.join("plugins");
    let root = match fs::symlink_metadata(&plugins_dir) {
        Ok(meta) => Some(meta),
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => {
            return Err(error).with_context(|| format!("failed to read {}", plugins_dir.display()));
        }
    };
    let blocked = root.as_ref().is_some_and(|meta| !meta.is_dir());

    let mut entries = Vec::new();
    if root.as_ref().is_some_and(fs::Metadata::is_dir) {
        let listed = fs::read_dir(&plugins_dir)
            .with_context(|| format!("failed to read {}", plugins_dir.display()))?;
        for entry in listed {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let meta = fs::symlink_metadata(entry.path())?;
            let is_symlink = meta.file_type().is_symlink();
            let is_dir = meta.is_dir() && !is_symlink;
            entries.push(Entry {
                rel: Path::new("plugins").join(&name),
                path: entry.path(),
                name,
                is_dir,
                is_symlink,
            });
        }
        entries.sort_by(|one, other| one.name.cmp(&other.name));
    }

    let installed = if blocked {
        BTreeSet::new()
    } else {
        installed_plugins()?
    };
    let managed: BTreeSet<&str> = app.plugins.iter().map(|plugin| plugin.id).collect();

    let mut extras = Vec::new();
    if blocked {
        extras.push(Extra {
            path: PathBuf::from("plugins"),
            action: Action::Direct,
        });
    } else {
        for entry in &entries {
            if managed.contains(entry.name.as_str()) && entry.is_dir {
                continue;
            }
            extras.push(Extra {
                path: entry.rel.clone(),
                action: if entry.is_dir && !entry.is_symlink && !entry.name.starts_with('.') {
                    Action::Tern(entry.name.clone())
                } else {
                    Action::Direct
                },
            });
        }
    }

    let plugins = app
        .plugins
        .iter()
        .map(|plugin| {
            let entry = entries.iter().find(|entry| entry.name == plugin.id);
            let listed = installed.contains(plugin.id);
            let standing = if let Some(entry) = entry.filter(|entry| entry.is_dir) {
                let differing = compare_dir(&entry.path, plugin)?;
                if differing.is_empty() && listed {
                    Standing::Installed
                } else {
                    Standing::Outdated(differing)
                }
            } else if entry.is_some()
                || listed
                || entries
                    .iter()
                    .any(|entry| entry.name == format!("{}.path", plugin.id))
            {
                Standing::Outdated(expected_files(plugin))
            } else {
                Standing::NotInstalled
            };
            Ok((plugin, standing))
        })
        .collect::<Result<Vec<_>>>()?;

    Ok(State { plugins, extras })
}

struct Entry {
    name: String,
    path: PathBuf,
    rel: PathBuf,
    is_dir: bool,
    is_symlink: bool,
}

/// Install one of lum's plugins with `tern plugin install --force`.
pub(super) fn install(plugin: &'static Plugin) -> Result<()> {
    let folder = tempfile::tempdir().context("failed to make a temporary folder")?;
    for (path, text) in plugin.files {
        let file = folder.path().join(path);
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("failed to create {}", parent.display()))?;
        }
        fs::write(&file, text).with_context(|| format!("failed to write {}", file.display()))?;
    }

    let tern = tern()?;
    let mut command = Command::new(tern);
    command
        .args(["plugin", "install"])
        .arg(folder.path())
        .arg("--force");
    run_tool(&mut command)
        .with_context(|| format!("failed to install Tern plugin {}", plugin.id))
        .map(|_| ())
}

/// Remove an extra plugin entry, through Tern when it is a real plugin folder.
pub(super) fn execute_extra(folder: &Folder, extra: &Extra) -> Result<()> {
    match &extra.action {
        Action::Tern(id) => match remove(id) {
            Ok(()) => Ok(()),
            Err(error) => {
                tracing::warn!(?error, "tern plugin remove failed; deleting directly");
                folder.delete(&extra.path)
            }
        },
        Action::Direct => folder.delete(&extra.path),
    }
}

/// Every entry in the plugins folder, for an uninstall.
pub(super) fn uninstall_entries(app: &App, folder: &Folder) -> Result<Vec<Extra>> {
    if app.plugins.is_empty() {
        return Ok(Vec::new());
    }

    let plugins_dir = folder.path.join("plugins");
    let root = match fs::symlink_metadata(&plugins_dir) {
        Ok(meta) => meta,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(error).with_context(|| format!("failed to read {}", plugins_dir.display()));
        }
    };
    if !root.is_dir() {
        return Ok(vec![Extra {
            path: PathBuf::from("plugins"),
            action: Action::Direct,
        }]);
    }

    let tern_present = find_program("tern").is_some();
    let listed = fs::read_dir(&plugins_dir)
        .with_context(|| format!("failed to read {}", plugins_dir.display()))?;
    let mut entries = Vec::new();
    for entry in listed {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        let meta = fs::symlink_metadata(entry.path())?;
        let is_symlink = meta.file_type().is_symlink();
        let is_dir = meta.is_dir() && !is_symlink;
        entries.push(Entry {
            rel: Path::new("plugins").join(&name),
            path: entry.path(),
            name,
            is_dir,
            is_symlink,
        });
    }
    entries.sort_by(|one, other| one.name.cmp(&other.name));
    Ok(entries
        .into_iter()
        .map(|entry| Extra {
            path: entry.rel,
            action: if tern_present
                && entry.is_dir
                && !entry.is_symlink
                && !entry.name.starts_with('.')
            {
                Action::Tern(entry.name)
            } else {
                Action::Direct
            },
        })
        .collect())
}

fn tern() -> Result<PathBuf> {
    find_program("tern").context("tern is not on PATH")
}

fn installed_plugins() -> Result<BTreeSet<String>> {
    let tern = tern()?;
    let mut command = Command::new(tern);
    command.args(["plugin", "list", "--json"]);
    let output = run_tool(&mut command).context("failed to list Tern plugins")?;
    let catalog: Catalog =
        serde_json::from_str(&output).context("failed to read Tern's plugin list")?;
    Ok(catalog
        .plugins
        .into_iter()
        .map(|plugin| plugin.id)
        .collect())
}

fn remove(id: &str) -> Result<()> {
    let tern = tern()?;
    let mut command = Command::new(tern);
    command.args(["plugin", "remove", id]);
    run_tool(&mut command)
        .with_context(|| format!("failed to remove Tern plugin {id}"))
        .map(|_| ())
}

fn expected_files(plugin: &Plugin) -> Vec<PathBuf> {
    plugin
        .files
        .iter()
        .map(|(path, _)| Path::new("plugins").join(plugin.id).join(path))
        .collect()
}

fn compare_dir(dir: &Path, plugin: &Plugin) -> Result<Vec<PathBuf>> {
    let expected: BTreeMap<PathBuf, Vec<u8>> = plugin
        .files
        .iter()
        .map(|(path, text)| (PathBuf::from(path), text.as_bytes().to_vec()))
        .collect();
    let expected_dirs = ancestor_dirs(expected.keys());
    let mut actual_files = BTreeMap::new();
    let mut actual_dirs = BTreeSet::new();
    let mut actual_other = BTreeSet::new();
    walk(
        dir,
        Path::new(""),
        &mut actual_files,
        &mut actual_dirs,
        &mut actual_other,
    )?;

    let mut differing = BTreeSet::new();
    for (path, wanted) in &expected {
        if actual_files.get(path) != Some(wanted) {
            differing.insert(path.clone());
        }
    }
    for path in actual_files
        .keys()
        .filter(|path| !expected.contains_key(*path))
    {
        differing.insert(path.clone());
    }
    for path in expected_dirs.symmetric_difference(&actual_dirs) {
        differing.insert(path.clone());
    }
    differing.extend(actual_other);
    Ok(differing
        .into_iter()
        .map(|path| Path::new("plugins").join(plugin.id).join(path))
        .collect())
}

fn ancestor_dirs<'a>(paths: impl Iterator<Item = &'a PathBuf>) -> BTreeSet<PathBuf> {
    let mut dirs = BTreeSet::new();
    for path in paths {
        for parent in path.ancestors().skip(1) {
            if !parent.as_os_str().is_empty() {
                dirs.insert(parent.to_path_buf());
            }
        }
    }
    dirs
}

fn walk(
    root: &Path,
    relative: &Path,
    files: &mut BTreeMap<PathBuf, Vec<u8>>,
    dirs: &mut BTreeSet<PathBuf>,
    other: &mut BTreeSet<PathBuf>,
) -> Result<()> {
    let mut entries = fs::read_dir(root.join(relative))?
        .collect::<std::io::Result<Vec<_>>>()
        .with_context(|| format!("failed to read {}", root.join(relative).display()))?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = relative.join(entry.file_name());
        let meta = fs::symlink_metadata(entry.path())?;
        if meta.file_type().is_symlink() {
            other.insert(path);
        } else if meta.is_dir() {
            dirs.insert(path.clone());
            walk(root, &path, files, dirs, other)?;
        } else if meta.is_file() {
            let contents = fs::read(entry.path())
                .with_context(|| format!("failed to read {}", entry.path().display()))?;
            files.insert(path, contents);
        } else {
            other.insert(path);
        }
    }
    Ok(())
}
