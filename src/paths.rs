use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use directories::{BaseDirs, ProjectDirs, UserDirs};

fn project_dirs() -> Result<ProjectDirs> {
    ProjectDirs::from("dev", "ppowo", "lum").context("failed to determine platform directories")
}

fn xdg_config_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from)
}

fn xdg_data_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from)
}

fn xdg_state_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME").map(PathBuf::from)
}

pub(crate) fn config_file(filename: &str) -> Result<PathBuf> {
    let dir = match xdg_config_dir() {
        Some(dir) => dir.join("lum"),
        None => project_dirs()?.config_dir().to_path_buf(),
    };
    Ok(dir.join(filename))
}

pub(crate) fn data_dir(name: &str) -> Result<PathBuf> {
    let dir = match xdg_data_dir() {
        Some(dir) => dir.join("lum"),
        None => project_dirs()?.data_dir().to_path_buf(),
    };
    Ok(dir.join(name))
}

pub(crate) fn state_dir(name: &str) -> Result<PathBuf> {
    let dir = match xdg_state_dir() {
        Some(dir) => dir.join("lum"),
        None => {
            let dirs = project_dirs()?;
            dirs.state_dir()
                .unwrap_or_else(|| dirs.data_dir())
                .to_path_buf()
        }
    };
    Ok(dir.join(name))
}

pub(crate) fn bin_dir() -> Result<PathBuf> {
    data_dir("bin")
}

pub(crate) fn env_state_file() -> Result<PathBuf> {
    config_file("env-state.json")
}

/// The folder a variable names, unless it is unset or empty.
fn dir_in(variable: &str) -> Option<PathBuf> {
    std::env::var_os(variable)
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
}

/// mise's config folder, where mise itself looks: $MISE_CONFIG_DIR, else `mise` in
/// $XDG_CONFIG_HOME or ~/.config, on macOS and Windows too.
pub(crate) fn mise_config_dir() -> Result<PathBuf> {
    match dir_in("MISE_CONFIG_DIR") {
        Some(dir) => Ok(dir),
        None => Ok(xdg_config_home()?.join("mise")),
    }
}

/// Homebrew's global Brewfile folder: `homebrew` in $XDG_CONFIG_HOME or ~/.config.
/// lum passes the file explicitly, so it does not depend on Homebrew's default search.
pub(crate) fn homebrew_config_dir() -> Result<PathBuf> {
    Ok(xdg_config_home()?.join("homebrew"))
}

/// mpv's config folder, where mpv itself looks: $MPV_HOME, else `mpv` in $XDG_CONFIG_HOME or
/// ~/.config, which on macOS is not the Library folder.
pub(crate) fn mpv_config_dir() -> Result<PathBuf> {
    match dir_in("MPV_HOME") {
        Some(dir) => Ok(dir),
        None => Ok(xdg_config_home()?.join("mpv")),
    }
}

/// Tern's config folder, where Tern itself looks: $TERN_CONFIG_DIR, else `Tern` in the user's
/// application data on macOS and Windows, and `tern` in $XDG_CONFIG_HOME or ~/.config elsewhere.
pub(crate) fn tern_config_dir() -> Result<PathBuf> {
    match dir_in("TERN_CONFIG_DIR") {
        Some(dir) => Ok(dir),
        None if cfg!(any(target_os = "macos", windows)) => {
            Ok(base_dirs()?.config_dir().join("Tern"))
        }
        None => Ok(xdg_config_home()?.join("tern")),
    }
}

/// Where zsh looks for its startup files: $ZDOTDIR, else the home folder itself.
pub(crate) fn zsh_config_dir() -> Result<PathBuf> {
    dir_in("ZDOTDIR").map_or_else(home_dir, Ok)
}

pub(crate) fn git_id_config_file() -> Result<PathBuf> {
    config_file("git-identities.json")
}

pub(crate) fn git_id_data_dir() -> Result<PathBuf> {
    data_dir("git-id")
}

pub(crate) fn log_dir() -> Result<PathBuf> {
    state_dir("logs")
}

/// $XDG_CONFIG_HOME when it is absolute, else ~/.config. Cross-platform apps
/// such as mGBA read it on macOS too, where lum's own config lives elsewhere.
pub(crate) fn xdg_config_home() -> Result<PathBuf> {
    xdg_home("XDG_CONFIG_HOME", ".config")
}

fn xdg_home(variable: &str, fallback: &str) -> Result<PathBuf> {
    match std::env::var_os(variable).map(PathBuf::from) {
        Some(dir) if dir.is_absolute() => Ok(dir),
        _ => home_path(fallback),
    }
}

fn base_dirs() -> Result<BaseDirs> {
    BaseDirs::new().context("failed to determine platform directories")
}

/// The ROMs folder in the home folder. `lum backup create roms` backs it up.
pub(crate) const ROMS_FOLDER: &str = "ROMs";

/// Resolve home directory or bail.
pub(crate) fn home_dir() -> Result<PathBuf> {
    UserDirs::new()
        .map(|d| d.home_dir().to_path_buf())
        .context("cannot determine home directory")
}

/// Join a relative path to the home directory.
pub(crate) fn home_path(relative: &str) -> Result<PathBuf> {
    Ok(home_dir()?.join(relative))
}

/// Expand a `~/` prefix to the home directory, if present.
pub(crate) fn expand_path(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/")
        && let Some(home) = UserDirs::new().map(|d| d.home_dir().to_path_buf())
    {
        return home.join(rest);
    }
    PathBuf::from(path)
}

/// Canonicalize a path, falling back to a cleaned non-canonical version.
pub(crate) fn normalize_path(path: &Path) -> PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.components().collect())
}
