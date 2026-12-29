//! `keyboard` and `mouse`: macOS's settings for them, and `rosetta`. See `README.md`.

use std::process::Command;

use anyhow::{Result, bail, ensure};

use crate::{
    items::{DELETE, INSTALL, Intent, Item, NOT_INSTALLED, Ownership, Plan, Run, SET, State},
    process::{run_in_terminal, run_tool},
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

    fn ownership(&self) -> Ownership {
        Ownership::Partial
    }

    fn platform_unavailable(&self) -> Option<String> {
        self.unsupported_platform()
    }

    fn state(&self) -> Result<State> {
        if let Some(reason) = self.unsupported_platform() {
            return Ok(State::Unavailable(reason));
        }
        let set = self
            .settings
            .iter()
            .filter(|setting| is_set(setting))
            .count();
        Ok(if set == self.settings.len() {
            State::Installed
        } else if set == 0 {
            State::NotInstalled
        } else {
            State::Outdated
        })
    }

    fn plan(&'static self, _intent: Intent, _force: bool) -> Result<Plan> {
        if let Some(reason) = self.unsupported_platform() {
            bail!(reason);
        }
        let mut plan = Plan::new();
        for setting in self.settings.iter().filter(|setting| !is_set(setting)) {
            let (key, kind, value, what) = setting;
            let what = format!("{key} to {value} ({what})");
            plan.step(SET, what, move |_| {
                defaults(&["write", "-g", key, kind, value]).map(drop)
            });
        }
        plan.follow_up(LOG_OUT);
        Ok(plan)
    }

    /// Go back to macOS's own values.
    fn uninstall(&self, run: &mut Run) -> Result<()> {
        if let Some(reason) = self.unsupported_platform() {
            bail!(reason);
        }
        for setting in self.settings.iter().filter(|setting| is_set(setting)) {
            let (key, ..) = setting;
            run.step(DELETE, key, || defaults(&["delete", "-g", key]).map(drop))?;
        }
        ensure!(run.changed, NOT_INSTALLED);
        run.follow_up(LOG_OUT);
        Ok(())
    }
}

impl Settings {
    fn unsupported_platform(&self) -> Option<String> {
        (!cfg!(target_os = "macos")).then(|| "only supported on macOS".into())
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

    fn ownership(&self) -> Ownership {
        Ownership::Partial
    }

    fn platform_unavailable(&self) -> Option<String> {
        self.unsupported_platform()
    }

    fn uninstall_refusal(&self) -> Option<&'static str> {
        Some("macOS has no way to uninstall it")
    }

    fn state(&self) -> Result<State> {
        if let Some(reason) = self.unsupported_platform() {
            return Ok(State::Unavailable(reason));
        }
        let receipt = ["--pkg-info", "com.apple.pkg.RosettaUpdateAuto"];
        Ok(match run_tool(Command::new("pkgutil").args(receipt)) {
            Ok(_) => State::Installed,
            Err(_) => State::NotInstalled,
        })
    }

    fn plan(&'static self, _intent: Intent, _force: bool) -> Result<Plan> {
        if let Some(reason) = self.unsupported_platform() {
            bail!(reason);
        }
        let mut plan = Plan::new();
        if self.state()? != State::Installed {
            plan.step(INSTALL, "Rosetta (accepts Apple's license)", move |_| {
                let mut install = Command::new("softwareupdate");
                install.args(["--install-rosetta", "--agree-to-license"]);
                run_in_terminal("softwareupdate --install-rosetta", &mut install)
            });
        }
        Ok(plan)
    }

    fn uninstall(&self, _: &mut Run) -> Result<()> {
        bail!("macOS has no way to uninstall it")
    }
}

impl Rosetta {
    fn unsupported_platform(&self) -> Option<String> {
        if !cfg!(target_os = "macos") {
            Some("only supported on macOS".into())
        } else if !cfg!(target_arch = "aarch64") {
            Some("only supported on Apple Silicon Macs".into())
        } else {
            None
        }
    }
}
