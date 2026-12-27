//! Homebrew's configuration: the list of apps and tools `brew bundle --global` goes by, and the
//! settings every `brew` command reads.

use std::path::Path;

use super::{
    catalog::App,
    part::{Part, Source, built_in},
};

pub(super) const HOMEBREW: App = App {
    name: "homebrew",
    description: "Homebrew: the list of a Mac's apps and tools, and brew's settings",
    systems: &["macos"],
    folder: crate::paths::homebrew_config_dir,
    shares_folder: false,
    is_config,
    parts: &[Part {
        name: "settings",
        source: Source::BuiltIn(&[built_in!("Brewfile"), built_in!("brew.env")]),
    }],
    font: None,
    programs: &[("brew", "get it from https://brew.sh.")],
    running: None,
    then: Some("run `brew bundle install --global` to install what is new in the Brewfile."),
};

/// What brew reads as configuration. It keeps which taps are trusted in the same folder.
fn is_config(path: &Path) -> bool {
    [
        "Brewfile",
        "brew.env",
        "livecheck_watchlist.txt",
        "services",
    ]
    .iter()
    .any(|name| path.starts_with(name))
}
