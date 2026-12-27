//! `lum macos`: macOS's settings for the keyboard and the mouse, and Rosetta. See `README.md` and
//! ADR-0051.

use std::process::Command;

use anyhow::{Result, ensure};

use crate::{
    apps::{run_in_terminal, run_tool},
    cli::MacosCommand,
};

/// A setting as `defaults write -g` takes it, key, type and value, and what it does.
type Setting = (&'static str, &'static str, &'static str, &'static str);

const KEYBOARD: &[Setting] = &[
    (
        "ApplePressAndHoldEnabled",
        "-bool",
        "false",
        "a key held down repeats",
    ),
    ("KeyRepeat", "-int", "1", "fast"),
    ("InitialKeyRepeat", "-int", "15", "after a short delay"),
];

const MOUSE: &[Setting] = &[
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
];

pub fn run(command: MacosCommand) -> Result<()> {
    ensure!(
        cfg!(target_os = "macos"),
        "lum macos is only supported on macOS"
    );
    match command {
        MacosCommand::Keyboard { dry_run } => set(KEYBOARD, dry_run),
        MacosCommand::Mouse { dry_run } => set(MOUSE, dry_run),
        MacosCommand::Rosetta { dry_run } => rosetta(dry_run),
    }
}

fn set(settings: &[Setting], dry_run: bool) -> Result<()> {
    let mut changed = false;
    for (key, kind, value, what) in settings {
        // It fails for a setting that has never been changed.
        let there = run_tool(Command::new("defaults").args(["read", "-g", key]));
        if number(there.unwrap_or_default().trim()) == number(value) {
            println!("\u{2022} {key}: up to date ({what})");
        } else if dry_run {
            println!("\u{2022} {key}: would set to {value} ({what})");
        } else {
            run_tool(Command::new("defaults").args(["write", "-g", key, kind, value]))?;
            println!("\u{2713} Set {key} to {value} ({what})");
            changed = true;
        }
    }
    if changed {
        println!("Note: log out and back in to use them.");
    }
    Ok(())
}

/// A setting by its value: `defaults` prints true as 1, and 3.0 as 3.
fn number(value: &str) -> Option<f64> {
    match value {
        "true" => Some(1.0),
        "false" => Some(0.0),
        value => value.parse().ok(),
    }
}

/// Install what runs programs made for Intel Macs on Apple silicon.
fn rosetta(dry_run: bool) -> Result<()> {
    let receipt = ["--pkg-info", "com.apple.pkg.RosettaUpdateAuto"];
    if !cfg!(target_arch = "aarch64") {
        println!("\u{2022} Rosetta: not needed on an Intel Mac");
    } else if run_tool(Command::new("pkgutil").args(receipt)).is_ok() {
        println!("\u{2022} Rosetta: already installed");
    } else if dry_run {
        println!("\u{2022} Rosetta: would install");
    } else {
        let mut install = Command::new("softwareupdate");
        install.args(["--install-rosetta", "--agree-to-license"]);
        run_in_terminal("softwareupdate --install-rosetta", &mut install)?;
        println!("\u{2713} Installed Rosetta");
    }
    Ok(())
}
