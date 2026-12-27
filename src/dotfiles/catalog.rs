//! The apps whose configuration lum keeps.

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::{homebrew::HOMEBREW, mise::MISE, mpv::MPV, part::Part, tern::TERN, zsh::ZSH};

/// An app and its whole configuration. Adding one to lum is adding one of these to `APPS`.
pub(crate) struct App {
    pub name: &'static str,
    pub description: &'static str,
    /// The systems lum has it for, as `std::env::consts::OS` names them.
    pub systems: &'static [&'static str],
    /// The config folder, where the app itself looks for it.
    pub folder: fn() -> Result<PathBuf>,
    /// Whether that folder holds more than the app's own, as the home folder does for zsh. Then
    /// `is_config` has to name the app's files one by one.
    pub shares_folder: bool,
    /// Whether a path in the config folder is configuration, all of which is lum's. The rest is
    /// what the app keeps there for itself, and lum never touches it.
    pub is_config: fn(&Path) -> bool,
    /// What lum puts there, in this order.
    pub parts: &'static [Part],
    /// A font of `lum fonts` that the configuration names.
    pub font: Option<&'static str>,
    /// Programs the setup runs, each with what to say when it is not on `PATH`.
    pub programs: &'static [(&'static str, &'static str)],
    /// For an app that keeps its configuration in memory while it runs.
    pub running: Option<Running>,
    /// What is left for the user to do after an install that changed something.
    pub then: Option<&'static str>,
}

pub(crate) struct Running {
    /// Have the app read the configuration in its folder again, and say whether it does.
    pub reload: fn(&Path) -> Result<bool>,
    /// What the user can do when it does not.
    pub restart: &'static str,
}

const APPS: &[App] = &[HOMEBREW, MISE, MPV, TERN, ZSH];

/// The apps lum has for this system.
pub(crate) fn apps() -> impl Iterator<Item = &'static App> {
    APPS.iter()
        .filter(|app| app.systems.contains(&std::env::consts::OS))
}

pub(crate) fn lookup(name: &str) -> Result<&'static App> {
    apps()
        .find(|app| app.name == name)
        .ok_or_else(|| crate::cli::unknown_name("app", name, apps().map(|app| app.name)))
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value};

    use super::*;
    use crate::dotfiles::part::Source;

    #[test]
    fn an_app_that_shares_its_folder_leaves_the_rest_of_it_alone() {
        for app in APPS.iter().filter(|app| app.shares_folder) {
            for path in [
                "",
                ".config",
                ".ssh/id_ed25519",
                "Documents",
                ".zsh_history",
            ] {
                let is_config = (app.is_config)(Path::new(path));
                assert!(!is_config, "lum would delete {path:?} for {}", app.name);
            }
        }
    }

    #[test]
    fn what_lum_puts_in_place_is_configuration() {
        for app in APPS {
            for part in app.parts {
                for path in part.paths() {
                    let is_config = (app.is_config)(Path::new(path));
                    assert!(is_config, "lum would not see {path} of {}", app.name);
                }
                let Source::BuiltIn(files) = &part.source else {
                    continue;
                };
                for (path, text) in files.iter().filter(|(path, _)| path.ends_with(".json")) {
                    let settings = serde_json::from_str::<Map<String, Value>>(text);
                    assert!(settings.is_ok(), "{path} holds no settings");
                }
            }
        }
    }
}
