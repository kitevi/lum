//! The apps whose configuration lum keeps.

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::{font::Font, mpv::MPV, part::Part, tern::TERN};

/// A plugin package that an app's own command line installs and removes.
pub(crate) struct Plugin {
    pub id: &'static str,
    /// Files of the package, relative to its root, as in the app's config folder.
    pub files: &'static [(&'static str, &'static str)],
}

/// An app and its whole configuration. Adding one to lum is adding one of these to `APPS`.
pub(crate) struct App {
    pub name: &'static str,
    pub description: &'static str,
    /// The systems lum supports it on, as `std::env::consts::OS` names them. It is listed
    /// everywhere, and `unavailable` elsewhere.
    pub systems: &'static [&'static str],
    /// The app itself. Without it on `PATH`, its configuration is not installed or updated.
    pub target: &'static str,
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
    /// Older marks that still name lum's configuration.
    pub old_marks: &'static [(&'static str, &'static str)],
    /// Plugins that the app's own command line installs and removes.
    pub plugins: &'static [Plugin],
    /// A font that the configuration names.
    pub font: Option<Font>,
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

/// Every app lum has a configuration for.
pub(crate) fn apps() -> impl Iterator<Item = &'static App> {
    APPS.iter()
}

impl App {
    /// Why this configuration cannot run on this platform, if it cannot.
    pub(crate) fn unsupported_platform(&self) -> Option<String> {
        if self.systems.contains(&std::env::consts::OS) {
            return None;
        }
        Some(format!(
            "{} configuration is only supported on {}",
            self.name,
            platform_list(self.systems)
        ))
    }
}

fn platform_label(os: &'static str) -> &'static str {
    match os {
        "linux" => "Linux",
        "macos" => "macOS",
        "windows" => "Windows",
        other => other,
    }
}

fn platform_list(systems: &[&'static str]) -> String {
    let names: Vec<_> = systems.iter().map(|os| platform_label(os)).collect();
    match names.as_slice() {
        [] => "no platform".to_owned(),
        [one] => (*one).to_owned(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Map, Value};

    use super::*;
    use crate::{dotfiles::part::Source, homebrew, mise};

    #[test]
    fn lum_knows_its_own_configuration() {
        for app in APPS.iter().chain([&mise::CONFIG, &homebrew::CONFIG]) {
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
