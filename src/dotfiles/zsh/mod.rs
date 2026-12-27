//! zsh's configuration. `config/` holds its startup files, which zsh reads in the home folder.

use std::path::Path;

use super::{
    catalog::App,
    part::{Part, Source, built_in},
};

pub(super) const ZSH: App = App {
    name: "zsh",
    description: "zsh, a shell: environment, editor, prompt and shortcuts",
    systems: &["linux", "macos"],
    folder: crate::paths::zsh_config_dir,
    shares_folder: true,
    is_config,
    parts: &[Part {
        name: "settings",
        source: Source::BuiltIn(&[built_in!(".zprofile"), built_in!(".zshrc")]),
    }],
    font: None,
    programs: &[
        ("zsh", "install it with your package manager."),
        ("starship", "without it the prompt is zsh's own."),
        (
            "mise",
            "without it there are no runtimes and tools of mise's.",
        ),
    ],
    running: None,
    then: Some("open a new shell to use it. Those that are open keep what they had."),
};

/// The startup files zsh reads. Everything else in the home folder is none of lum's business.
fn is_config(path: &Path) -> bool {
    [".zshenv", ".zprofile", ".zshrc", ".zlogin", ".zlogout"]
        .iter()
        .any(|name| path.starts_with(name))
}
