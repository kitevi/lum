//! A piece of an app's configuration.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

use anyhow::{Result, ensure};
use serde_json::{Value, json};

use super::repository::Repository;

/// Files by their path in a config folder.
pub(crate) type Files = BTreeMap<PathBuf, Vec<u8>>;

/// Files that are installed and shown as one. lum compares them with what is there, and keeps no
/// record of what it installed.
pub(crate) struct Part {
    pub name: &'static str,
    pub source: Source,
}

pub(crate) enum Source {
    /// Built into lum: the path in the config folder and the text.
    BuiltIn(&'static [(&'static str, &'static str)]),
    Repository(Repository),
}

/// What a part should be.
#[derive(Default)]
pub(crate) struct Wanted {
    /// The path in the config folder and the contents, in the order to write them.
    pub files: Vec<(PathBuf, Vec<u8>)>,
    /// The commit they are from, if they come from a repository.
    pub commit: Option<String>,
}

impl Wanted {
    /// The files that are not in `there`, or say something else in it.
    pub fn differing(&self, there: &Files) -> Vec<&(PathBuf, Vec<u8>)> {
        self.files
            .iter()
            .filter(|(path, wanted)| !there.get(path).is_some_and(|there| same(there, wanted)))
            .collect()
    }
}

/// A file of an app's `config/`: its path there and in the app's config folder, and its text. More
/// files of `config/` are appended to it.
macro_rules! built_in {
    ($path:literal $(+ $more:literal)*) => {
        (
            $path,
            concat!(
                include_str!(concat!("config/", $path))
                $(, include_str!(concat!("config/", $more)))*
            ),
        )
    };
}
pub(crate) use built_in;

impl Part {
    /// Where the part goes in the config folder: files, or folders with all that is in them.
    pub fn paths(&self) -> Vec<&'static str> {
        match &self.source {
            Source::BuiltIn(files) => files.iter().map(|(path, _)| *path).collect(),
            Source::Repository(repository) => {
                repository.files.iter().map(|(_, path)| *path).collect()
            }
        }
    }

    /// Whether a path in the config folder is this part's.
    pub fn has(&self, path: &Path) -> bool {
        self.paths().iter().any(|own| path.starts_with(own))
    }

    /// What the part should be. That of a repository is downloaded, or fails without `fetch`.
    pub fn wanted(&self, fetch: bool) -> Result<Wanted> {
        match &self.source {
            Source::BuiltIn(files) => Ok(Wanted {
                files: files
                    .iter()
                    .map(|(path, text)| (path.into(), text.as_bytes().to_vec()))
                    .collect(),
                commit: None,
            }),
            Source::Repository(repository) => {
                ensure!(fetch, "not fetched");
                repository.fetch()
            }
        }
    }

    /// The settings an install changes in lum's own JSON files, one per line.
    pub fn changes(&self, there: &Files) -> Vec<String> {
        let Source::BuiltIn(files) = &self.source else {
            return Vec::new();
        };
        files
            .iter()
            .filter(|(path, _)| path.ends_with(".json"))
            .filter_map(|(path, text)| Some(changes(there.get(Path::new(path))?, text)))
            .flatten()
            .collect()
    }
}

/// Whether two files say the same. An app may write JSON in another order and layout.
fn same(one: &[u8], other: &[u8]) -> bool {
    let json = |text| serde_json::from_slice::<Value>(text).ok();
    one == other || json(one).is_some_and(|one| json(other) == Some(one))
}

/// What turns the settings of one JSON file into lum's, one line per setting. The value of one lum
/// does not have is left out: Tern keeps the environment of agents there, tokens included.
fn changes(there: &[u8], lums: &str) -> Vec<String> {
    // An app starts over from a file that holds no settings, and so does lum.
    let settings = |text: &[u8]| {
        serde_json::from_slice(text)
            .ok()
            .filter(Value::is_object)
            .unwrap_or_else(|| json!({}))
    };
    let (there, lums) = (settings(there), settings(lums.as_bytes()));
    json_patch::diff(&there, &lums)
        .iter()
        .map(|change| {
            let keys: Vec<_> = change
                .path()
                .tokens()
                .map(|key| key.decoded().into_owned())
                .collect();
            let path = change.path().as_str();
            let from = match (there.pointer(path), lums.pointer(path)) {
                (None, _) => "(unset)".to_owned(),
                (Some(value), Some(lums)) if !lums.is_object() => value.to_string(),
                (Some(_), _) => "(not shown)".to_owned(),
            };
            let to = lums
                .pointer(path)
                .map_or_else(|| "(unset)".to_owned(), Value::to_string);
            format!("{}: {from} -> {to}", keys.join("."))
        })
        .collect()
}
