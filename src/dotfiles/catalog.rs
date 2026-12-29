//! The apps whose configuration lum keeps.

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::{mpv::MPV, part::Part, tern::TERN};
use crate::fonts::catalog::FontSpec;

/// An app and its whole configuration. Adding one to lum is adding one of these to `APPS`.
pub(crate) struct App {
    pub name: &'static str,
    pub description: &'static str,
    /// The systems lum has it for, as `std::env::consts::OS` names them.
    pub systems: &'static [&'static str],
    /// The config folder, where the app itself looks for it.
    pub folder: fn() -> Result<PathBuf>,
    /// Whether a path in the config folder is configuration, all of which is lum's. The rest is
    /// what the app keeps there for itself, and lum never touches it.
    pub is_config: fn(&Path) -> bool,
    /// What lum puts there, in this order.
    pub parts: &'static [Part],
    /// One of these files and a text in it, by which lum knows its configuration from any other.
    /// Neither may change, or lum no longer knows what an older one installed.
    pub mark: (&'static str, &'static str),
    /// A font that the configuration names.
    pub font: Option<FontSpec>,
    /// Programs the setup runs, each with what to say when it is not on `PATH`.
    pub programs: &'static [(&'static str, &'static str)],
    /// For an app that keeps its configuration in memory while it runs.
    pub running: Option<Running>,
}

pub(crate) struct Running {
    /// Have the app read the configuration in its folder again, and say whether it does.
    pub reload: fn(&Path) -> Result<bool>,
    /// What to say when it does.
    pub reloaded: &'static str,
    /// What the user can do when it does not.
    pub restart: &'static str,
}

const APPS: &[App] = &[MPV, TERN];

/// The apps lum has for this system.
pub(crate) fn apps() -> impl Iterator<Item = &'static App> {
    APPS.iter()
        .filter(|app| app.systems.contains(&std::env::consts::OS))
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value};

    use super::*;
    use crate::{dotfiles::part::Source, mise};

    #[test]
    fn lum_knows_its_own_configuration() {
        for app in APPS.iter().chain([&mise::CONFIG]) {
            let (file, text) = app.mark;
            let marked = app.parts.iter().any(|part| {
                let Source::BuiltIn(files) = &part.source else {
                    return false;
                };
                files
                    .iter()
                    .any(|(path, contents)| *path == file && contents.contains(text))
            });
            assert!(marked, "{} has no {text:?} in {file}", app.name);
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
