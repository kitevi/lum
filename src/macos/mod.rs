//! `keyboard` and `mouse`: macOS's settings for them, and `rosetta`. See `README.md` and
//! ADR-0053.

use std::process::Command;

use anyhow::{Result, bail, ensure};

use crate::{
    apps::{run_in_terminal, run_tool},
    items::{DELETE, INSTALL, Item, NOT_INSTALLED, Run, SET, State},
};

/// Some of macOS's settings, all of which lum sets.
pub(crate) struct Settings {
    name: &'static str,
    description: &'static str,
    settings: &'static [Setting],
}

/// A setting as `defaults write -g` takes it, key, type and value, and what it does.
type Setting = (&'static str, &'static str, &'static str, &'static str);

pub(crate) const KEYBOARD: Settings = Settings {
    name: "keyboard",
    description: "Has a key that is held down repeat, fast and after a short delay",
    settings: &[
        (
            "ApplePressAndHoldEnabled",
            "-bool",
            "false",
            "a key held down repeats",
        ),
        ("KeyRepeat", "-int", "1", "fast"),
        ("InitialKeyRepeat", "-int", "15", "after a short delay"),
    ],
};

pub(crate) const MOUSE: Settings = Settings {
    name: "mouse",
    description: "Speeds of the mouse, without pointer acceleration and natural scrolling",
    settings: &[
        ("com.apple.mouse.scaling", "-float", "3", "tracking speed"),
        (
            "com.apple.mouse.linear",
            "-bool",
            "true",
            "no pointer acceleration",
        ),
        (
            "com.apple.mouse.doubleClickThreshold",
            "-float",
            "0.15",
            "double-click speed",
        ),
        (
            "com.apple.scrollwheel.scaling",
            "-float",
            "1.7",
            "scrolling speed",
        ),
        (
            "com.apple.swipescrolldirection",
            "-bool",
            "false",
            "no natural scrolling",
        ),
    ],
};

impl Item for Settings {
    fn name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> &'static str {
        "macos"
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn is_shared(&self) -> bool {
        true
    }

    /// Some of them alone can be the user's own, so only all of them count.
    fn state(&self) -> Result<State> {
        Ok(if self.settings.iter().all(is_set) {
            State::Installed
        } else {
            State::NotInstalled
        })
    }

    fn install(&self, run: &mut Run) -> Result<()> {
        for setting in self.settings.iter().filter(|setting| !is_set(setting)) {
            let (key, kind, value, what) = setting;
            run.step(SET, format!("{key} to {value} ({what})"), || {
                defaults(&["write", "-g", key, kind, value]).map(drop)
            })?;
        }
        run.follow_up(LOG_OUT);
        Ok(())
    }

    /// Go back to macOS's own values.
    fn uninstall(&self, run: &mut Run) -> Result<()> {
        for setting in self.settings.iter().filter(|setting| is_set(setting)) {
            let (key, ..) = setting;
            run.step(DELETE, key, || defaults(&["delete", "-g", key]).map(drop))?;
        }
        ensure!(run.changed, NOT_INSTALLED);
        run.follow_up(LOG_OUT);
        Ok(())
    }
}

const LOG_OUT: &str = "Log out and back in for it.";

/// Whether a setting has lum's value.
fn is_set((key, _, value, _): &Setting) -> bool {
    // It fails for a setting that has never been changed.
    let there = defaults(&["read", "-g", key]).unwrap_or_default();
    number(there.trim()) == number(value)
}

fn defaults(args: &[&str]) -> Result<String> {
    run_tool(Command::new("defaults").args(args))
}

/// A setting by its value: `defaults` prints true as 1, and 3.0 as 3.
fn number(value: &str) -> Option<f64> {
    match value {
        "true" => Some(1.0),
        "false" => Some(0.0),
        value => value.parse().ok(),
    }
}

/// What runs programs made for Intel Macs on Apple silicon.
pub(crate) struct Rosetta;

impl Item for Rosetta {
    fn name(&self) -> &'static str {
        "rosetta"
    }

    fn category(&self) -> &'static str {
        "macos"
    }

    fn description(&self) -> &'static str {
        "Runs programs made for Intel Macs on Apple silicon"
    }

    fn is_shared(&self) -> bool {
        true
    }

    fn state(&self) -> Result<State> {
        let receipt = ["--pkg-info", "com.apple.pkg.RosettaUpdateAuto"];
        Ok(match run_tool(Command::new("pkgutil").args(receipt)) {
            Ok(_) => State::Installed,
            Err(_) => State::NotInstalled,
        })
    }

    fn install(&self, run: &mut Run) -> Result<()> {
        if self.state()? == State::Installed {
            return Ok(());
        }
        run.step(INSTALL, "", || {
            let mut install = Command::new("softwareupdate");
            install.args(["--install-rosetta", "--agree-to-license"]);
            run_in_terminal("softwareupdate --install-rosetta", &mut install)
        })
    }

    fn uninstall(&self, _: &mut Run) -> Result<()> {
        bail!("macOS has no way to uninstall it")
    }
}
