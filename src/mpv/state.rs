//! What lum installed in mpv's config folder, so an update replaces exactly that.

use std::{
    collections::BTreeMap,
    fs, io,
    io::Write as _,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct MpvState {
    /// The config folder the files are in. lum keeps one, the one it installed into last.
    #[serde(default)]
    pub dir: Option<PathBuf>,
    #[serde(default)]
    pub scripts: BTreeMap<String, ScriptState>,
}

/// An installed script: the commit its files are from, and the files by their path in
/// the config folder.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ScriptState {
    pub commit: String,
    pub files: Vec<String>,
    #[serde(default)]
    pub helper: Option<HelperState>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct HelperState {
    /// The release the program is from.
    pub version: String,
    pub files: Vec<String>,
}

impl ScriptState {
    /// Every file lum put there for this script.
    pub(crate) fn all_files(&self) -> impl Iterator<Item = &str> {
        let helper = self.helper.iter().flat_map(|helper| &helper.files);
        self.files.iter().chain(helper).map(String::as_str)
    }
}

/// What lum installed in `dir`. Files it installed in another folder say nothing about this
/// one, and must not be touched by their paths here.
pub(crate) fn load(dir: &Path) -> Result<MpvState> {
    let path = crate::paths::mpv_state_file()?;
    let state: MpvState = match fs::read_to_string(&path) {
        Ok(text) => serde_json::from_str(&text)
            .with_context(|| format!("failed to read {}", path.display()))?,
        Err(error) if error.kind() == io::ErrorKind::NotFound => MpvState::default(),
        Err(error) => {
            return Err(error).with_context(|| format!("failed to read {}", path.display()));
        }
    };
    if state.dir.as_deref().is_some_and(|recorded| recorded != dir) {
        return Ok(MpvState::default());
    }
    Ok(state)
}

/// Swap the new state in with one rename, so a crash never leaves half of it.
pub(crate) fn save(dir: &Path, state: &mut MpvState) -> Result<()> {
    state.dir = Some(dir.to_path_buf());
    let path = crate::paths::mpv_state_file()?;
    let dir = path.parent().context("state file has no folder")?;
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    temp.write_all(serde_json::to_string_pretty(state)?.as_bytes())?;
    temp.persist(&path)
        .map_err(|error| error.error)
        .with_context(|| format!("failed to write {}", path.display()))?;
    Ok(())
}
