//! What lum puts in mpv's config folder: scripts from GitHub, and settings in mpv's files.
//! Images open in image mode, with nsxiv's keys (`src/mpv/README.md`).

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
    // nsxiv's thumbnail mode: a gallery of the playlist. Each copy of the worker makes
    // thumbnails beside the others.
    Script {
        name: "gallery-view",
        owner: "occivink",
        repo: "mpv-gallery-view",
        files: &[
            ("scripts/playlist-view.lua", "scripts/playlist-view.lua"),
            ("script-modules/gallery.lua", "script-modules/gallery.lua"),
            (
                "scripts/gallery-thumbgen.lua",
                "scripts/gallery-thumbgen-1.lua",
            ),
            (
                "scripts/gallery-thumbgen.lua",
                "scripts/gallery-thumbgen-2.lua",
            ),
            (
                "scripts/gallery-thumbgen.lua",
                "scripts/gallery-thumbgen-3.lua",
            ),
            (
                "scripts/gallery-thumbgen.lua",
                "scripts/gallery-thumbgen-4.lua",
            ),
        ],
        helper: None,
    },
    // Only its status line: mpv does the rest of an image viewer itself.
    Script {
        name: "image-viewer",
        owner: "occivink",
        repo: "mpv-image-viewer",
        files: &[("scripts/status-line.lua", "scripts/status-line.lua")],
        helper: None,
    },
];

/// The files lum keeps settings in, each with the keys it owns.
pub(crate) static SETTINGS: [&SettingsSpec; 5] = [
    &MPV_CONF,
    &INPUT_CONF,
    &UOSC_CONF,
    &PLAYLIST_VIEW_CONF,
    &STATUS_LINE_CONF,
];

/// Hardware decoding through what each OS offers: VAAPI on Linux, VideoToolbox on macOS.
const HWDEC: &str = if cfg!(target_os = "macos") {
    "videotoolbox"
} else {
    "vaapi"
};

/// Whether the file shows as an image: a still that is not a song's cover, or an animated
/// GIF, WebP or PNG, which mpv plays as video. Between files, when there is no track, it
/// is whether the last one did, so image mode does not flicker off and on.
const IMAGE: &str = "(function(v) if v then return (v.image and not v.albumart) or ({gif=1, webp_anim=1, apng=1})[v.codec] end return get('user-data/lum/image') == '1' end)(get('current-tracks/video'))";

/// Whether image mode is on and the file is a video or a song.
const NOT_IMAGE: &str = "get('user-data/lum/image') == '1' and (get('current-tracks/audio') or (function(v) return v and not v.image and not ({gif=1, webp_anim=1, apng=1})[v.codec] end)(get('current-tracks/video')))";

const ANIMATION: &str = "(function(v) return v and not v.image and ({gif=1, webp_anim=1, apng=1})[v.codec] end)(get('current-tracks/video'))";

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
        // An image stays until the next is asked for.
        setting("image-display-duration", "inf"),
        // Opening a file lists the others of its kind in its folder: images or videos.
        setting("autocreate-playlist", "same"),
        // Each file starts unzoomed, centered, upright and unflipped.
        setting(
            "reset-on-next-file",
            "video-zoom,panscan,video-align-x,video-align-y,video-rotate,vf",
        ),
        // Image mode: images show at their own size, or fit the window when bigger, with a
        // status line and without uosc's playback controls; the screen may sleep.
        profile("image", "profile-cond", IMAGE),
        profile("image", "profile-restore", "copy"),
        profile(
            "image",
            "script-opts-add",
            "status_line-enabled=yes,uosc-disable_elements=\"timeline,controls,volume,speed\"",
        ),
        profile("image", "video-unscaled", "downscale-big"),
        profile("image", "video-recenter", "yes"),
        profile("image", "auto-window-resize", "no"),
        profile("image", "prefetch-playlist", "yes"),
        profile("image", "stop-screensaver", "no"),
        // Image mode's keys, the `image` section of input.conf, which lets a drag move the
        // window: mpv starts none over a section without allow-vo-dragging. The flag
        // outlives the gap between two files, which the profiles above cannot see past.
        profile("image-bindings", "profile-cond", IMAGE),
        profile(
            "image-bindings",
            "input-commands",
            "no-osd set user-data/lum/image 1; enable-section image allow-hide-cursor+allow-vo-dragging",
        ),
        profile("non-image", "profile-cond", NOT_IMAGE),
        profile(
            "non-image",
            "input-commands",
            "no-osd set user-data/lum/image 0; disable-section image",
        ),
        // An animation loops instead of moving on.
        profile("image-animation", "profile-cond", ANIMATION),
        profile("image-animation", "profile-restore", "copy"),
        profile("image-animation", "loop-file", "inf"),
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
        // nsxiv's keys, while an image shows: the next, previous, tenth next and previous,
        // first and last image, the gallery, dropping an image from the list, reloading it,
        // and the status line.
        image("n", "playlist-next"),
        image("SPACE", "playlist-next"),
        image("p", "playlist-prev"),
        image("BS", "playlist-prev"),
        image("]", "add playlist-pos 10"),
        image("[", "add playlist-pos -10"),
        image("HOME", "no-osd set playlist-pos 0"),
        image("END", "no-osd set playlist-pos-1 ${playlist-count}"),
        image("g", "keypress HOME"),
        image("G", "keypress END"),
        image("ENTER", "script-binding playlist_view/playlist-view-toggle"),
        image("D", "playlist-remove current"),
        image("r", "playlist-play-index current"),
        image("b", "script-binding status_line/status-line-toggle"),
        // Panning: a fifth of the window with the arrows and h, j, k, l, which press the
        // arrows so the gallery moves with them too; a whole window with Ctrl; to an edge
        // with H, J, K, L, and back to the middle with z.
        image("LEFT", "repeatable script-binding positioning/pan-x -0.2"),
        image("DOWN", "repeatable script-binding positioning/pan-y 0.2"),
        image("UP", "repeatable script-binding positioning/pan-y -0.2"),
        image("RIGHT", "repeatable script-binding positioning/pan-x 0.2"),
        image("h", "repeatable keypress LEFT"),
        image("j", "repeatable keypress DOWN"),
        image("k", "repeatable keypress UP"),
        image("l", "repeatable keypress RIGHT"),
        image("PGUP", "repeatable script-binding positioning/pan-y -1"),
        image("PGDWN", "repeatable script-binding positioning/pan-y 1"),
        image("Ctrl+k", "repeatable keypress PGUP"),
        image("Ctrl+j", "repeatable keypress PGDWN"),
        image("Ctrl+UP", "repeatable keypress PGUP"),
        image("Ctrl+DOWN", "repeatable keypress PGDWN"),
        image("Ctrl+h", "repeatable script-binding positioning/pan-x -1"),
        image("Ctrl+l", "repeatable script-binding positioning/pan-x 1"),
        image(
            "Ctrl+LEFT",
            "repeatable script-binding positioning/pan-x -1",
        ),
        image(
            "Ctrl+RIGHT",
            "repeatable script-binding positioning/pan-x 1",
        ),
        image("H", "no-osd set video-align-x -1"),
        image("J", "no-osd set video-align-y 1"),
        image("K", "no-osd set video-align-y -1"),
        image("L", "no-osd set video-align-x 1"),
        image(
            "z",
            "no-osd set video-align-x 0; no-osd set video-align-y 0",
        ),
        // Zoom, and the size an image starts at: its own (=), its own unless it is bigger
        // than the window (w), fit to the window (W), or filling it (F).
        image("+", "add video-zoom 0.5"),
        image("KP_ADD", "add video-zoom 0.5"),
        image("-", "add video-zoom -0.5"),
        image("KP_SUBTRACT", "add video-zoom -0.5"),
        image(
            "=",
            "no-osd set video-zoom 0; no-osd set panscan 0; set video-unscaled yes",
        ),
        image(
            "w",
            "no-osd set video-zoom 0; no-osd set panscan 0; set video-unscaled downscale-big",
        ),
        image(
            "W",
            "no-osd set video-zoom 0; no-osd set panscan 0; set video-unscaled no",
        ),
        image(
            "F",
            "no-osd set video-zoom 0; no-osd set video-unscaled no; set panscan 1",
        ),
        // Rotation and flips.
        image("<", "cycle-values video-rotate 270 180 90 0"),
        image(">", "cycle-values video-rotate 90 180 270 0"),
        image(
            "?",
            "cycle-values video-rotate 90 180 270 0; cycle-values video-rotate 90 180 270 0",
        ),
        image("|", "vf toggle hflip"),
        image("_", "vf toggle vflip"),
        // Gamma, brightness and contrast.
        image("{", "add gamma -3"),
        image("}", "add gamma 3"),
        image("Ctrl+g", "set gamma 0"),
        image("Ctrl+[", "add brightness -3"),
        image("Ctrl+]", "add brightness 3"),
        image("(", "add contrast -3"),
        image(")", "add contrast 3"),
        // Smooth or sharp scaling, a checkerboard behind transparency, and a slideshow.
        image(
            "a",
            "cycle-values scale nearest lanczos; cycle-values dscale nearest hermite",
        ),
        image("A", "cycle-values background color tiles"),
        image(
            "s",
            "cycle-values image-display-duration 5 inf; no-osd set pause no",
        ),
        // The mouse only drags the window, as with video: its buttons and wheel do nothing.
        image("MBTN_LEFT", "ignore"),
        image("MBTN_LEFT_DBL", "ignore"),
        image("Ctrl+MBTN_LEFT", "ignore"),
        image("MBTN_MID", "ignore"),
        image("MBTN_RIGHT", "ignore"),
        image("MBTN_BACK", "ignore"),
        image("MBTN_FORWARD", "ignore"),
        image("WHEEL_UP", "ignore"),
        image("WHEEL_DOWN", "ignore"),
        image("WHEEL_LEFT", "ignore"),
        image("WHEEL_RIGHT", "ignore"),
        image("Ctrl+WHEEL_UP", "ignore"),
        image("Ctrl+WHEEL_DOWN", "ignore"),
        // Playing an animation, and stepping through its frames.
        image("Ctrl+SPACE", "cycle pause"),
        image("Ctrl+a", "cycle pause"),
        image("Ctrl+n", "frame-step"),
        image("Ctrl+p", "frame-back-step"),
    ],
};

static UOSC_CONF: SettingsSpec = SettingsSpec {
    file: uosc_conf,
    dialect: Dialect::MpvConf,
    // Open the next file in the folder when the current one ends.
    values: &[setting("autoload", "yes")],
};

static PLAYLIST_VIEW_CONF: SettingsSpec = SettingsSpec {
    file: playlist_view_conf,
    dialect: Dialect::MpvConf,
    // nsxiv's keys to mark and to drop an image; r reloads, it does not pick at random.
    // No mouse, as in the rest of image mode. Square thumbnails, as nsxiv's, which suit
    // pages as well as photos, larger in larger windows.
    values: &[
        setting("FLAG", "m"),
        setting("REMOVE", "D"),
        setting("RANDOM", ""),
        setting("mouse_support", "no"),
        setting(
            "thumbnail_size",
            "(ww * wh <= 1366 * 768) and {128, 128} or (ww * wh <= 1920 * 1200) and {192, 192} or {256, 256}",
        ),
    ],
};

static STATUS_LINE_CONF: SettingsSpec = SettingsSpec {
    file: status_line_conf,
    dialect: Dialect::MpvConf,
    // Image mode turns it on.
    values: &[setting("enabled", "no")],
};

/// An option before the first profile of `mpv.conf`, or a binding of no input section.
const fn setting(key: &'static str, value: &'static str) -> Setting {
    profile("", key, value)
}

/// An option of a profile of `mpv.conf`.
const fn profile(name: &'static str, key: &'static str, value: &'static str) -> Setting {
    Setting {
        section: name,
        key,
        value: Value::Text(value),
    }
}

/// A binding of the input section that image mode turns on.
const fn image(key: &'static str, command: &'static str) -> Setting {
    profile("image", key, command)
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

fn playlist_view_conf(dir: &Path) -> Result<PathBuf> {
    Ok(dir.join("script-opts").join("playlist_view.conf"))
}

fn status_line_conf(dir: &Path) -> Result<PathBuf> {
    Ok(dir.join("script-opts").join("status_line.conf"))
}
