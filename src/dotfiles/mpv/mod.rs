//! mpv's configuration: `config/` holds lum's files, laid out as in mpv's config folder, and the
//! scripts come from GitHub.

use std::path::Path;

use super::{
    catalog::App,
    part::{Part, Source, built_in},
    repository::Repository,
};

pub(super) const MPV: App = App {
    name: "mpv",
    description: "mpv, a player for video and images: settings and scripts",
    systems: &["linux", "macos"],
    target: "mpv",
    folder: crate::paths::mpv_config_dir,
    is_config,
    parts: &[
        Part {
            name: "settings",
            source: Source::BuiltIn(&[
                #[cfg(not(target_os = "macos"))]
                built_in!("mpv.conf" + "mpv.linux.conf"),
                #[cfg(target_os = "macos")]
                built_in!("mpv.conf" + "mpv.macos.conf"),
                built_in!("input.conf"),
                built_in!("script-opts/playlist_view.conf"),
                built_in!("script-opts/status_line.conf"),
                #[cfg(target_os = "linux")]
                built_in!("script-opts/uosc.conf"),
            ]),
        },
        Part {
            name: "uosc",
            source: Source::Repository(Repository {
                repo: "tomasklaen/uosc",
                files: &[
                    ("src/uosc", "scripts/uosc"),
                    ("src/fonts/uosc_icons.otf", "fonts/uosc_icons.otf"),
                    ("src/fonts/uosc_textures.ttf", "fonts/uosc_textures.ttf"),
                ],
            }),
        },
        Part {
            name: "thumbfast",
            source: Source::Repository(Repository {
                repo: "po5/thumbfast",
                files: &[("thumbfast.lua", "scripts/thumbfast.lua")],
            }),
        },
        // nsxiv's thumbnail mode: a gallery of the playlist. Each copy of the worker makes
        // thumbnails beside the others.
        Part {
            name: "gallery-view",
            source: Source::Repository(Repository {
                repo: "occivink/mpv-gallery-view",
                files: &[
                    ("scripts/playlist-view.lua", "scripts/playlist-view.lua"),
                    ("script-modules/gallery.lua", "script-modules/gallery.lua"),
                    (THUMBNAILER, "scripts/gallery-thumbgen-1.lua"),
                    (THUMBNAILER, "scripts/gallery-thumbgen-2.lua"),
                    (THUMBNAILER, "scripts/gallery-thumbgen-3.lua"),
                    (THUMBNAILER, "scripts/gallery-thumbgen-4.lua"),
                ],
            }),
        },
        // Only its status line: mpv does the rest of an image viewer itself.
        Part {
            name: "image-viewer",
            source: Source::Repository(Repository {
                repo: "occivink/mpv-image-viewer",
                files: &[("scripts/status-line.lua", "scripts/status-line.lua")],
            }),
        },
        // Skips sponsored segments of YouTube videos; its requests go through Python 3.
        Part {
            name: "sponsorblock",
            source: Source::Repository(Repository {
                repo: "po5/mpv_sponsorblock",
                files: &[
                    ("sponsorblock.lua", "scripts/sponsorblock.lua"),
                    ("sponsorblock_shared", "scripts/sponsorblock_shared"),
                ],
            }),
        },
    ],
    mark: ("mpv.conf", "Written by lum"),
    old_marks: &[],
    plugins: &[],
    font: None,
    programs: &[
        (
            "mpv",
            if cfg!(target_os = "macos") {
                "`lum homebrew install` installs it."
            } else {
                "install it with your package manager."
            },
        ),
        (
            "ffmpeg",
            "the gallery needs it to make thumbnails; `lum mise install` installs it.",
        ),
        (
            "python3",
            "sponsorblock needs it to skip segments; `lum mise install` installs it.",
        ),
    ],
    running: None,
};

const THUMBNAILER: &str = "scripts/gallery-thumbgen.lua";

/// Everything but what mpv and SponsorBlock write there themselves: where playback stopped and
/// both histories, which are in this folder on macOS, and the ID segments are submitted under.
fn is_config(path: &Path) -> bool {
    ![
        "watch_later",
        "watch_history.jsonl",
        "command_history.txt",
        "scripts/sponsorblock_shared/sponsorblock.txt",
    ]
    .iter()
    .any(|state| path.starts_with(state))
}
