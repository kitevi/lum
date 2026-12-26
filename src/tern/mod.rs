//! Tern's config folder as lum sets it up. `config/` holds what goes there, laid out as it is
//! there.

use std::{
    env, fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use shared_child::SharedChild;
use tempfile::NamedTempFile;

use crate::{
    apps::{count, field, install::remove_path, settings::replace},
    cli::TernCommand,
    fonts,
};

/// A theme or plugin lum installs: its files, by their path in the config folder.
struct Part {
    name: &'static str,
    files: &'static [(&'static str, &'static str)],
}

impl Part {
    /// The theme's file or the plugin's folder. All of it is lum's.
    fn path(&self, dir: &Path) -> PathBuf {
        let path = Path::new(self.files[0].0).iter().take(2);
        dir.join(path.collect::<PathBuf>())
    }

    fn exists(&self, dir: &Path) -> bool {
        self.path(dir).symlink_metadata().is_ok()
    }

    /// Whether the part's files are as this lum has them. lum carries the files, so it compares
    /// them instead of recording what it installed.
    fn in_place(&self, dir: &Path) -> bool {
        self.files.iter().all(|(path, text)| {
            fs::read(dir.join(path)).is_ok_and(|there| there == text.as_bytes())
        })
    }
}

/// A file of `config/`: its path there and in Tern's config folder, and its text.
macro_rules! file {
    ($path:literal) => {
        ($path, include_str!(concat!("config/", $path)))
    };
}

const PARTS: &[Part] = &[
    Part {
        name: "theme",
        files: &[file!("themes/github-light-colorblind.css")],
    },
    // A plugin's manifest goes last: a running Tern loads the plugin once it is there.
    Part {
        name: "always-a-tab",
        files: &[
            file!("plugins/always-a-tab/window.luau"),
            file!("plugins/always-a-tab/plugin.toml"),
        ],
    },
    Part {
        name: "drop-into-app",
        files: &[
            file!("plugins/drop-into-app/host.luau"),
            file!("plugins/drop-into-app/window.luau"),
            file!("plugins/drop-into-app/plugin.toml"),
        ],
    },
    Part {
        name: "ssh-colors",
        files: &[
            file!("plugins/ssh-colors/window.luau"),
            file!("plugins/ssh-colors/plugin.toml"),
        ],
    },
];

/// The settings lum owns, the same on every OS. A `null` keeps one at Tern's default.
const SETTINGS: &str = include_str!("config/settings.json");

/// The first font of `font_family`, from `lum fonts`.
const FONT: &str = "dmca-sans-serif";

const RESTART: &str =
    "Note: if Tern is open, run `tern restart` to finish. Programs in it keep running.";

pub fn run(command: TernCommand) -> Result<()> {
    let dir = crate::paths::tern_config_dir()?;
    match command {
        TernCommand::Install { dry_run } => install_cmd(&dir, dry_run),
        TernCommand::Status => status_cmd(&dir),
        TernCommand::Uninstall => uninstall_cmd(&dir),
        TernCommand::ConfigPath => {
            println!("{}", dir.display());
            Ok(())
        }
    }
}

fn install_cmd(dir: &Path, dry_run: bool) -> Result<()> {
    for part in PARTS {
        let name = part.name;
        if part.in_place(dir) {
            println!("\u{2022} {name}: already installed");
            continue;
        }
        let (done, would) = if part.exists(dir) {
            ("Updated", "update")
        } else {
            ("Installed", "install")
        };
        if dry_run {
            println!("\u{2022} {name}: would {would}");
            continue;
        }
        // A link goes, so that lum does not write into the folder behind it.
        if part.path(dir).is_symlink() {
            remove_path(&part.path(dir))?;
        }
        for (path, text) in part.files {
            let file = dir.join(path);
            replace(&file, text.as_bytes())
                .with_context(|| format!("failed to write {}", file.display()))?;
        }
        println!("\u{2713} {done} {name}");
    }

    let settings = Settings::read(dir, json_patch::merge)?;
    let changes = settings.changes();
    let set = count(changes.len(), "setting");
    let file = settings.file.display();
    if changes.is_empty() {
        println!("\u{2022} settings: in sync");
    } else if dry_run {
        println!("\u{2022} settings: would set {set} in {file}");
        for change in &changes {
            println!("    {change}");
        }
    } else {
        settings.write()?;
        println!("\u{2713} Set {set} in {file}");
    }
    // Also when the file was right already, since a window may be older than it.
    let reloaded = dry_run || reload(&settings.wanted)?;

    // Last, since the download can take minutes, and Tern may save a setting meanwhile.
    let new_font = install_font(dry_run)?;
    if new_font || !(reloaded || changes.is_empty()) {
        println!("{RESTART}");
    }
    if which::which("tern").is_err() {
        println!(
            "Note: tern is not on PATH; if it is not installed, get it from https://stencil.so/tern."
        );
    }
    Ok(())
}

fn status_cmd(dir: &Path) -> Result<()> {
    field("Config folder:", &dir.display().to_string());
    field(
        "tern:",
        &which::which("tern")
            .map_or_else(|_| "not found".into(), |path| path.display().to_string()),
    );
    let mut all_in_place = true;
    for part in PARTS {
        let in_place = part.in_place(dir);
        all_in_place &= in_place;
        let state = match (in_place, part.exists(dir)) {
            (true, _) => "installed",
            (false, true) => "outdated",
            (false, false) => "not installed",
        };
        field(&format!("{}:", part.name), state);
    }
    let font = fonts::installed(FONT)?;
    let state = if font { "installed" } else { "not installed" };
    field(&format!("{FONT}:"), state);

    let settings = Settings::read(dir, json_patch::merge)?;
    let changes = settings.changes();
    field(
        "settings.json:",
        &match changes.len() {
            0 => "in sync".to_owned(),
            changed => format!("{changed} to apply"),
        },
    );
    for change in &changes {
        println!("  {change}");
    }
    let mut own = settings.own()?;
    for folder in ["themes", "plugins"] {
        for entry in fs::read_dir(dir.join(folder)).into_iter().flatten() {
            let path = entry?.path();
            if !PARTS.iter().any(|part| part.path(dir) == path) {
                own.push(path.strip_prefix(dir)?.display().to_string());
            }
        }
    }
    own.sort();
    if !own.is_empty() {
        field("Only here:", &own.join(", "));
    }
    if !all_in_place || !font || !changes.is_empty() {
        println!("Run `lum tern install` to put lum's setup in place.");
    }
    Ok(())
}

fn uninstall_cmd(dir: &Path) -> Result<()> {
    let settings = Settings::read(dir, take_out)?;
    let changes = settings.changes();
    let parts: Vec<&Part> = PARTS.iter().filter(|part| part.exists(dir)).collect();
    if changes.is_empty() && parts.is_empty() {
        bail!("nothing of lum's is in {}", dir.display());
    }
    // The settings first, since one of them names the theme.
    if !changes.is_empty() {
        settings.write()?;
        let removed = count(changes.len(), "setting");
        println!(
            "\u{2713} Removed {removed} from {}",
            settings.file.display()
        );
    }
    for part in parts {
        remove_path(&part.path(dir))?;
        println!("\u{2713} Removed {}", part.name);
    }
    if !changes.is_empty() && !reload(&settings.wanted)? {
        println!("{RESTART}");
    }
    println!(
        "  The font stays, and so does everything else in {}",
        dir.display()
    );
    Ok(())
}

/// Install the font unless it is there, and say whether that was needed. Without it Tern uses the
/// next one `font_family` names, so a failed download stops nothing.
fn install_font(dry_run: bool) -> Result<bool> {
    if fonts::installed(FONT)? {
        println!("\u{2022} {FONT}: already installed");
    } else if dry_run {
        println!("\u{2022} {FONT}: would install");
    } else if let Err(error) = fonts::install(FONT) {
        println!("Note: Tern will use another font, since {FONT} did not install: {error:#}");
    } else {
        println!("\u{2713} Installed {FONT}");
        return Ok(true);
    }
    Ok(false)
}

/// Tern's `settings.json`: as it is, and as lum wants it.
struct Settings {
    file: PathBuf,
    /// The file is no list of settings. Tern starts over from such a one, and so does lum.
    damaged: bool,
    current: Value,
    wanted: Value,
}

impl Settings {
    /// Read the file. `change` turns its settings, given lum's, into the wanted ones.
    fn read(dir: &Path, change: fn(&mut Value, &Value)) -> Result<Self> {
        let file = dir.join("settings.json");
        let text = match fs::read(&file) {
            Err(error) if error.kind() == ErrorKind::NotFound => b"{}".to_vec(),
            text => text.with_context(|| format!("failed to read {}", file.display()))?,
        };
        let current = serde_json::from_slice(&text).ok().filter(Value::is_object);
        let damaged = current.is_none();
        let current = current.unwrap_or_else(|| json!({}));
        let mut wanted = current.clone();
        change(&mut wanted, &serde_json::from_str(SETTINGS)?);
        Ok(Self {
            file,
            damaged,
            current,
            wanted,
        })
    }

    fn write(&self) -> Result<()> {
        if self.damaged {
            let copy = self.file.with_extension("json.damaged");
            fs::copy(&self.file, &copy)
                .with_context(|| format!("failed to write {}", copy.display()))?;
            println!(
                "Note: settings.json was damaged; it is now {}",
                copy.display()
            );
        }
        replace(
            &self.file,
            serde_json::to_string_pretty(&self.wanted)?.as_bytes(),
        )
        .with_context(|| format!("failed to write {}", self.file.display()))
    }

    /// What writing the file changes, one line per setting.
    fn changes(&self) -> Vec<String> {
        json_patch::diff(&self.current, &self.wanted)
            .iter()
            .map(|change| {
                let value = |settings: &Value| {
                    settings
                        .pointer(change.path().as_str())
                        .map_or_else(|| "(unset)".to_owned(), Value::to_string)
                };
                format!(
                    "{}: {} -> {}",
                    setting(change),
                    value(&self.current),
                    value(&self.wanted)
                )
            })
            .collect()
    }

    /// The settings lum does not have. Tern writes only what differs from its defaults, so
    /// these were changed on this machine and nowhere else. Without their values, since an
    /// agent's environment, tokens included, is one of them.
    fn own(&self) -> Result<Vec<String>> {
        let mut lums = json!({});
        json_patch::merge(&mut lums, &serde_json::from_str(SETTINGS)?);
        Ok(json_patch::diff(&lums, &self.wanted)
            .iter()
            .map(setting)
            .collect())
    }
}

/// Take lum's settings out of Tern's, and the sections that leaves empty.
fn take_out(settings: &mut Value, lums: &Value) {
    let (Some(settings), Some(lums)) = (settings.as_object_mut(), lums.as_object()) else {
        return;
    };
    settings.retain(|name, value| match lums.get(name) {
        Some(section @ Value::Object(_)) => {
            take_out(value, section);
            *value != json!({})
        }
        owned => owned.is_none(),
    });
}

/// The name of the setting a change is about.
fn setting(change: &json_patch::PatchOperation) -> String {
    let keys: Vec<_> = change
        .path()
        .tokens()
        .map(|key| key.decoded().into_owned())
        .collect();
    keys.join(".")
}

/// Have every open Tern window take the settings over, and say whether they do. Each keeps its own
/// in memory, and would write those back over lum's with its next change.
///
/// The window lum runs in reads the file again. Then it sets the material it already has, since the
/// other windows follow when one saves. `tern ctl` goes on to that only once the first step has
/// worked, or the window would save its old settings. Most commands that save are answered at the
/// next shell prompt, which does not come while lum runs; `style` is not one of them.
fn reload(settings: &Value) -> Result<bool> {
    let (Some(_), Some(tern)) = (env::var_os("TERN_PANE"), env::var_os("TERN_EXE")) else {
        return Ok(false);
    };
    // Without one Tern's own applies, which is clear.
    let material = settings["material"].as_str().unwrap_or("Clear");
    let mut steps = NamedTempFile::new()?;
    writeln!(
        steps,
        "plugins run reload_config\nstyle {}",
        material.to_lowercase()
    )?;
    let mut ctl = Command::new(tern);
    ctl.args(["ctl", "--file"])
        .arg(steps.path())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // A window out of sight answers only after lum has ended, so no answer is no failure.
    let reloaded = SharedChild::spawn(&mut ctl)
        .and_then(|ctl| ctl.wait_timeout(Duration::from_secs(3)))
        .is_ok_and(|ended| ended.is_none_or(|status| status.success()));
    if reloaded {
        println!("\u{2713} Reloaded the settings of every Tern window");
    }
    Ok(reloaded)
}
