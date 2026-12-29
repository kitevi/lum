//! An app's config folder as it is.

use std::{
    collections::BTreeSet,
    fs,
    io::{self, ErrorKind, Write as _},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use tempfile::NamedTempFile;

use super::{
    catalog::App,
    part::{Files, Part},
};
use crate::paths::{config_file, home_dir, normalize_path, xdg_config_home};

#[derive(Clone)]
pub(super) struct Folder {
    pub path: PathBuf,
    /// Everything in it, by path, and only the top of what is not configuration.
    entries: Vec<(PathBuf, Kind)>,
}

#[derive(Clone, PartialEq)]
enum Kind {
    /// A file of the configuration.
    File,
    /// A folder of the configuration.
    Folder,
    /// A link, which is never followed: lum would change what is behind it.
    Link,
    /// What the app keeps for itself.
    State,
}

impl Folder {
    pub fn read(app: &App) -> Result<Self> {
        let path = (app.folder)()?;
        // A variable such as $MPV_HOME can name any folder, also the one that holds every app's.
        for other in [home_dir()?, xdg_config_home()?, config_file("")?] {
            ensure!(
                !normalize_path(&other).starts_with(normalize_path(&path)),
                "{} cannot be the config folder of {}: it holds other things, and lum would delete \
                 them",
                path.display(),
                app.name
            );
        }
        let mut entries = Vec::new();
        let mut folders = vec![PathBuf::new()];
        while let Some(folder) = folders.pop() {
            let shown = path.join(&folder);
            let listed = match fs::read_dir(&shown) {
                Err(error) if error.kind() == ErrorKind::NotFound => continue,
                listed => listed.with_context(|| format!("failed to read {}", shown.display()))?,
            };
            for entry in listed {
                let entry = entry?;
                let inner = folder.join(entry.file_name());
                let file_type = entry.file_type()?;
                let kind = if !(app.is_config)(&inner) {
                    Kind::State
                } else if file_type.is_file() {
                    Kind::File
                } else if file_type.is_dir() {
                    folders.push(inner.clone());
                    Kind::Folder
                } else {
                    Kind::Link
                };
                entries.push((inner, kind));
            }
        }
        entries.sort_by(|(one, _), (other, _)| one.cmp(other));
        Ok(Self { path, entries })
    }

    /// Whether there is no configuration in it.
    pub fn is_empty(&self) -> bool {
        let mut kinds = self.entries.iter().map(|(_, kind)| kind);
        !kinds.any(|kind| matches!(kind, Kind::File | Kind::Link))
    }

    /// The files of a part that are there.
    pub fn files(&self, part: &Part) -> Files {
        self.entries
            .iter()
            .filter(|(path, kind)| *kind == Kind::File && part.has(path))
            .map(|(path, _)| {
                // One that cannot be read is as good as one that differs.
                let contents = fs::read(self.path.join(path)).unwrap_or_default();
                (path.clone(), contents)
            })
            .collect()
    }

    /// What has to go so that only the `wanted` files are left of the configuration: files, links
    /// and folders that none of them goes in.
    pub fn extras(&self, wanted: &BTreeSet<PathBuf>) -> Vec<PathBuf> {
        let folders: BTreeSet<&Path> = wanted
            .iter()
            .flat_map(|path| path.ancestors().skip(1))
            .collect();
        // What stays, and the folders that lead to it.
        let stays: BTreeSet<&Path> = self
            .entries
            .iter()
            .filter(|(path, kind)| match kind {
                Kind::File => wanted.contains(path),
                Kind::Folder => folders.contains(path.as_path()),
                Kind::Link => false,
                Kind::State => true,
            })
            .flat_map(|(path, _)| path.ancestors())
            .chain([Path::new("")])
            .collect();
        self.entries
            .iter()
            .map(|(path, _)| path)
            .filter(|path| {
                !stays.contains(path.as_path())
                    && path.parent().is_some_and(|folder| stays.contains(folder))
            })
            .cloned()
            .collect()
    }

    pub fn delete(&self, path: &Path) -> Result<()> {
        remove_path(&self.path.join(path))
    }

    /// Swap a file in with one rename, so that an app that runs never reads half of it.
    pub fn write(&self, path: &Path, contents: &[u8]) -> Result<()> {
        let file = self.path.join(path);
        let swap = || -> io::Result<()> {
            let folder = file.parent().unwrap_or(&self.path);
            fs::create_dir_all(folder)?;
            let mut temp = NamedTempFile::new_in(folder)?;
            temp.write_all(contents)?;
            if let Ok(metadata) = fs::metadata(&file) {
                temp.as_file().set_permissions(metadata.permissions())?;
            }
            temp.persist(&file)?;
            Ok(())
        };
        swap().with_context(|| format!("failed to write {}", file.display()))
    }
}

/// Remove a file, symlink or folder; a missing one is fine.
fn remove_path(path: &Path) -> Result<()> {
    let removed = match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
        // Windows removes a link to a folder as it does a folder.
        Ok(_) => fs::remove_file(path).or_else(|error| fs::remove_dir(path).map_err(|_| error)),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    };
    removed.with_context(|| format!("failed to remove {}", path.display()))
}
