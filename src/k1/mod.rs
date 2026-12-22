//! `lum k1`: switch K1, the idle power saving of Intel's e1000e network ports, off now and at
//! every boot, or back on. Linux only. See `README.md` and ADR-0045.

use std::{fs, io::Write as _, path::PathBuf, process::Command};

use anyhow::{Context, Result, ensure};

use crate::cli::K1Command;

const DRIVER: &str = "e1000e";
/// The driver's flag. It reads the other way round: with the flag on, K1 is off.
const FLAG: &str = "disable-k1";
const NO_PORT: &str = "no network port here has a driver that can switch K1";

pub fn run(command: K1Command) -> Result<()> {
    ensure!(
        cfg!(target_os = "linux"),
        "lum k1 is only supported on Linux"
    );
    match command {
        K1Command::Off => off(),
        K1Command::On => on(),
        K1Command::Status => status(),
    }
}

/// A network port whose driver can switch K1.
struct Port {
    name: String,
    k1: bool,
}

fn off() -> Result<()> {
    let ports = ports()?;
    ensure!(!ports.is_empty(), NO_PORT);
    let (file, rule) = (rule_file(), rule()?);
    switch(&ports, false)?;
    if fs::read_to_string(&file).ok().as_ref() != Some(&rule) {
        let mut copy = tempfile::NamedTempFile::new().context("failed to write the udev rule")?;
        copy.write_all(rule.as_bytes())
            .context("failed to write the udev rule")?;
        as_root(
            Command::new("sudo")
                .args(["install", "-m", "644"])
                .arg(copy.path())
                .arg(&file),
        )?;
    }
    println!("K1 is off, now and at every boot.");
    Ok(())
}

fn on() -> Result<()> {
    let ports = ports()?;
    let file = rule_file();
    if file.exists() {
        as_root(Command::new("sudo").arg("rm").arg(&file))?;
    }
    ensure!(!ports.is_empty(), NO_PORT);
    switch(&ports, true)?;
    println!("K1 is on, and lum no longer switches it off at boot.");
    Ok(())
}

fn status() -> Result<()> {
    let ports = ports()?;
    if ports.is_empty() {
        println!("K1: unavailable ({NO_PORT})");
        return Ok(());
    }
    let k1 = ports.iter().any(|port| port.k1);
    println!("K1: {}", if k1 { "on" } else { "off" });
    let at_boot = if rule_file().exists() {
        "off"
    } else {
        "driver default"
    };
    println!("At boot: {at_boot}");
    for Port { name, .. } in &ports {
        println!(
            "{name}: {} packets arrived damaged and {} intact since boot",
            counter(name, "rx_crc_errors")?,
            counter(name, "rx_packets")?
        );
    }
    Ok(())
}

/// Switches K1 on the ports that need it. The driver restarts a port to apply the change, so
/// one that is already right is left alone.
fn switch(ports: &[Port], k1: bool) -> Result<()> {
    let flag = if k1 { "off" } else { "on" };
    for Port { name, .. } in ports.iter().filter(|port| port.k1 != k1) {
        println!("Restarting {name}: its link is gone for a few seconds.");
        as_root(Command::new("sudo").args(["ethtool", "--set-priv-flags", name, FLAG, flag]))?;
    }
    Ok(())
}

/// Runs a `sudo` command, which asks for the password on the terminal when it needs one.
fn as_root(command: &mut Command) -> Result<()> {
    tracing::info!(?command, "k1: running as root");
    let status = command.status().context("failed to run sudo")?;
    ensure!(status.success(), "{command:?} failed");
    Ok(())
}

/// The ports that run on e1000e with a driver that has the flag, by name.
fn ports() -> Result<Vec<Port>> {
    let dir = root().join("sys/class/net");
    let mut ports = Vec::new();
    for entry in fs::read_dir(&dir).with_context(|| format!("failed to read {}", dir.display()))? {
        let entry = entry?;
        let driver = fs::read_link(entry.path().join("device/driver"));
        if !driver.is_ok_and(|driver| driver.ends_with(DRIVER)) {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let flags = Command::new("ethtool")
            .args(["--show-priv-flags", &name])
            .output()
            .context("failed to run ethtool; install the ethtool package")?;
        if let Some(disabled) = flag(&String::from_utf8_lossy(&flags.stdout)) {
            ports.push(Port {
                name,
                k1: !disabled,
            });
        }
    }
    ports.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(ports)
}

/// Whether [`FLAG`] is on in what `ethtool --show-priv-flags` prints, or None without it.
fn flag(output: &str) -> Option<bool> {
    output.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        (name.trim() == FLAG).then(|| value.trim() == "on")
    })
}

/// One of the kernel's counters for a port.
fn counter(port: &str, name: &str) -> Result<u64> {
    let file = root().join(format!("sys/class/net/{port}/statistics/{name}"));
    fs::read_to_string(&file)
        .ok()
        .and_then(|text| text.trim().parse().ok())
        .with_context(|| format!("failed to read {}", file.display()))
}

/// The udev rule that switches K1 off whenever the driver adds a port, so at every boot.
fn rule() -> Result<String> {
    let ethtool =
        which::which("ethtool").context("ethtool not found; install the ethtool package")?;
    Ok(format!(
        "# Written by `lum k1 off`; `lum k1 on` removes it.\n\
         ACTION==\"add\", SUBSYSTEM==\"net\", DRIVERS==\"{DRIVER}\", \
         RUN+=\"{} --set-priv-flags $name {FLAG} on\"\n",
        ethtool.display()
    ))
}

fn rule_file() -> PathBuf {
    root().join("etc/udev/rules.d/81-e1000e-disable-k1.rules")
}

/// `/`, or the directory in `$LUM_K1_ROOT`, a test hook, that stands in for it.
fn root() -> PathBuf {
    std::env::var_os("LUM_K1_ROOT").map_or_else(|| PathBuf::from("/"), PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_flag_that_ethtool_prints() {
        let output = |state: &str| {
            format!("Private flags for enp0s31f6:\ns0ix-enabled: on\ndisable-k1  : {state}\n")
        };
        assert_eq!(flag(&output("on")), Some(true));
        assert_eq!(flag(&output("off")), Some(false));
        // A driver from before the flag.
        assert_eq!(
            flag("Private flags for enp0s31f6:\ns0ix-enabled: on\n"),
            None
        );
    }
}
