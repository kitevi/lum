//! mise's configuration: `config/` holds the one file with all of it.

use super::{
    catalog::App,
    part::{Part, Source, built_in},
};

pub(super) const MISE: App = App {
    name: "mise",
    description: "mise, which installs runtimes and command-line tools: the list of them",
    systems: &["linux", "macos", "windows"],
    folder: crate::paths::mise_config_dir,
    shares_folder: false,
    // What mise keeps for itself is in its state folder.
    is_config: |_| true,
    parts: &[Part {
        name: "settings",
        source: Source::BuiltIn(&[built_in!("config.toml")]),
    }],
    font: None,
    programs: &[("mise", "install it with your package manager.")],
    running: None,
    then: Some("run `mise install` to install what is new in the list."),
};
