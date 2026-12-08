//! What lum puts in mpv's config folder: scripts from GitHub, and settings in mpv's files.

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::apps::catalog::{Dialect, Setting, SettingsSpec, Value};

/// A script lum installs from a GitHub repository, at the newest commit of its default
/// branch. Adding a script to lum is adding one of these to `SCRIPTS`.
pub(crate) struct Script {
    pub name: &'static str,
    pub owner: &'static str,
    pub repo: &'static str,
    /// What to take from the repository and where it goes in the config folder, as paths
    /// in both: a folder ending in `/` with everything in it, or a single file.
    pub files: &'static [(&'static str, &'static str)],
    /// A program the script runs, which upstream builds only for its releases.
    pub helper: Option<Helper>,
}

/// A prebuilt program in the release assets of a script's repository.
pub(crate) struct Helper {
    /// The release asset: a zip laid out like the config folder.
    pub asset: &'static str,
    pub builds: &'static [HelperBuild],
}

pub(crate) struct HelperBuild {
    /// A `std::env::consts::OS` value.
    pub os: &'static str,
    /// The `std::env::consts::ARCH` values the program runs on.
    pub arch: &'static [&'static str],
    /// The program's path in the zip, which is also its path in the config folder.
    pub file: &'static str,
}

impl Script {
    /// Where the files of this script go in the config folder: its folders and single files.
    pub(crate) fn destinations(&self) -> impl Iterator<Item = &'static str> {
        self.files.iter().map(|(_, to)| to.trim_end_matches('/'))
    }

    /// The helper program for this OS and CPU, if upstream builds one.
    pub(crate) fn helper_build(&self) -> Option<(&Helper, &HelperBuild)> {
        let helper = self.helper.as_ref()?;
        let build = helper.builds.iter().find(|build| {
            build.os == std::env::consts::OS && build.arch.contains(&std::env::consts::ARCH)
        })?;
        Some((helper, build))
    }

    /// The variable that points a test at a local file instead of the network:
    /// `LUM_MPV_TEST_ARCHIVE_<NAME>` for the repository, `LUM_MPV_TEST_HELPER_<NAME>` for the zip.
    pub(crate) fn test_env(&self, kind: &str) -> String {
        format!(
            "LUM_MPV_TEST_{kind}_{}",
            self.name.replace('-', "_").to_ascii_uppercase()
        )
    }
}

pub(crate) const SCRIPTS: &[Script] = &[
    Script {
        name: "uosc",
        owner: "tomasklaen",
        repo: "uosc",
        files: &[
            ("src/uosc/", "scripts/uosc/"),
            ("src/fonts/uosc_icons.otf", "fonts/uosc_icons.otf"),
            ("src/fonts/uosc_textures.ttf", "fonts/uosc_textures.ttf"),
        ],
        // The command line tool uosc calls for subtitle search, downloads and the clipboard.
        // Upstream builds it for releases only, and the macOS build is for Intel: Apple
        // silicon runs it under Rosetta.
        helper: Some(Helper {
            asset: "uosc.zip",
            builds: &[
                HelperBuild {
                    os: "linux",
                    arch: &["x86_64"],
                    file: "scripts/uosc/bin/ziggy-linux",
                },
                HelperBuild {
                    os: "macos",
                    arch: &["x86_64", "aarch64"],
                    file: "scripts/uosc/bin/ziggy-darwin",
                },
            ],
        }),
    },
    Script {
        name: "thumbfast",
        owner: "po5",
        repo: "thumbfast",
        files: &[("thumbfast.lua", "scripts/thumbfast.lua")],
        helper: None,
    },
];

/// The files lum keeps settings in, each with the keys it owns.
pub(crate) static SETTINGS: [&SettingsSpec; 3] = [&MPV_CONF, &INPUT_CONF, &UOSC_CONF];

/// Hardware decoding through what each OS offers: VAAPI on Linux, VideoToolbox on macOS.
const HWDEC: &str = if cfg!(target_os = "macos") {
    "videotoolbox"
} else {
    "vaapi"
};

static MPV_CONF: SettingsSpec = SettingsSpec {
    file: mpv_conf,
    dialect: Dialect::MpvConf,
    values: &[
        // uosc draws its own title bar and border.
        setting("border", "no"),
        setting("osd-bar", "no"),
        setting("hwdec", HWDEC),
        // Let the window manager decide the size; mpv letterboxes inside it.
        setting("keepaspect-window", "no"),
        // Keeps uosc smooth while video plays.
        setting("video-sync", "display-resample"),
    ],
};

static INPUT_CONF: SettingsSpec = SettingsSpec {
    file: input_conf,
    dialect: Dialect::MpvInput,
    values: &[
        setting("MBTN_RIGHT", "script-binding uosc/menu"),
        setting("menu", "script-binding uosc/menu"),
        setting(">", "script-binding uosc/next"),
        setting("<", "script-binding uosc/prev"),
        setting("o", "script-binding uosc/open-file"),
        setting("p", "script-binding uosc/playlist"),
        setting("s", "script-binding uosc/subtitles"),
        setting("a", "script-binding uosc/audio"),
        setting("tab", "script-binding uosc/toggle-progress"),
    ],
};

static UOSC_CONF: SettingsSpec = SettingsSpec {
    file: uosc_conf,
    dialect: Dialect::MpvConf,
    // Open the next file in the folder when the current one ends.
    values: &[setting("autoload", "yes")],
};

/// An option before the first profile of `mpv.conf`, or a line of a file with no sections.
const fn setting(key: &'static str, value: &'static str) -> Setting {
    Setting {
        section: "",
        key,
        value: Value::Text(value),
    }
}

fn mpv_conf(dir: &Path) -> Result<PathBuf> {
    Ok(dir.join("mpv.conf"))
}

fn input_conf(dir: &Path) -> Result<PathBuf> {
    Ok(dir.join("input.conf"))
}

fn uosc_conf(dir: &Path) -> Result<PathBuf> {
    Ok(dir.join("script-opts").join("uosc.conf"))
}
