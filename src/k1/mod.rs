//! `lum setup`'s `disable-k1` item: switch K1, the idle power saving of Intel's e1000e network ports,
//! off now and at every boot, or back on. Linux only. See `README.md`.

use std::{fs, io::Write as _, path::Path, path::PathBuf, process::Command};

use anyhow::{Context, Result, bail, ensure};

use crate::items::{
    DELETE, INSTALL, Intent, Item, NOT_INSTALLED, Ownership, Plan, Run, SET, State, UPDATE,
};

pub(crate) struct K1;

const DRIVER: &str = "e1000e";
/// The driver's flag. It reads the other way round: with the flag on, K1 is off.
const FLAG: &str = "disable-k1";
const NO_PORT: &str = "no network port here has a driver that can switch K1";

impl Item for K1 {
    fn name(&self) -> &'static str {
        "disable-k1"
    }

    fn category(&self) -> &'static str {
        "linux"
    }

    fn description(&self) -> &'static str {
        "Switches K1 off, now and at every boot, so Intel e1000e ports stop damaging packets"
    }

    fn ownership(&self) -> Ownership {
        Ownership::Partial
    }

    fn platform_unavailable(&self) -> Option<String> {
        unsupported_platform()
    }

    fn state(&self) -> Result<State> {
        if let Some(reason) = unsupported_platform() {
            return Ok(State::Unavailable(reason));
        }
        let ports = match ports() {
            Ok(ports) => ports,
            Err(error) => return Ok(State::Unavailable(format!("{error:#}"))),
        };
        if ports.is_empty() {
            return Ok(State::Unavailable(NO_PORT.into()));
        }
        let wanted = rule()?;
        let rule_ok =
            fs::read_to_string(rule_file()).is_ok_and(|existing| rule_matches(&existing, &wanted));
        let off = ports.iter().all(|port| !port.k1);
        Ok(match (off, rule_ok) {
            (true, true) => State::Installed,
            (false, false) => State::NotInstalled,
            _ => State::Outdated,
        })
    }

    fn status_details(&self) -> Result<Vec<String>> {
        let ports = ports()?;
        let k1 = ports.iter().any(|port| port.k1);
        let at_boot = if rule_file().exists() {
            "off"
        } else {
            "driver default"
        };
        let mut lines = vec![
            format!("K1: {}", if k1 { "on" } else { "off" }),
            format!("At boot: {at_boot}"),
        ];
        for Port { name, .. } in &ports {
            lines.push(format!(
                "{name}: {} packets arrived damaged and {} intact since boot",
                counter(name, "rx_crc_errors")?,
                counter(name, "rx_packets")?
            ));
        }
        Ok(lines)
    }

    fn plan(&'static self, _intent: Intent, _force: bool) -> Result<Plan> {
        if let Some(reason) = unsupported_platform() {
            bail!(reason);
        }
        let ports = ports()?;
        ensure!(!ports.is_empty(), NO_PORT);
        let file = rule_file();
        let rule = rule()?;
        let existing = fs::read_to_string(&file).ok();
        let mut plan = Plan::new();
        for port in ports.iter().filter(|port| port.k1) {
            let name = port.name.clone();
            plan.step(
                SET,
                format!("{name} to K1 off (the link is gone for a few seconds)"),
                move |_| set_flag(&name, false),
            );
        }
        if !existing
            .as_deref()
            .is_some_and(|existing| rule_matches(existing, &rule))
        {
            let verb = if existing.is_none() { INSTALL } else { UPDATE };
            let what = file.display().to_string();
            plan.step(verb, what, move |_| install_rule(&file, &rule));
        }
        Ok(plan)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        if let Some(reason) = unsupported_platform() {
            bail!(reason);
        }
        let ports = ports()?;
        ensure!(!ports.is_empty(), NO_PORT);
        let file = rule_file();
        if file.exists() {
            let what = file.display().to_string();
            run.step(DELETE, what, move || {
                as_root(Command::new("sudo").arg("rm").arg(&file))
            })?;
        }
        for port in ports.iter().filter(|port| !port.k1) {
            let name = port.name.clone();
            run.step(
                SET,
                format!("{name} to K1 on (the link is gone for a few seconds)"),
                move || set_flag(&name, true),
            )?;
        }
        ensure!(run.changed, NOT_INSTALLED);
        Ok(())
    }
}

fn unsupported_platform() -> Option<String> {
    (!cfg!(target_os = "linux")).then(|| "only supported on Linux".into())
}

/// A network port whose driver can switch K1.
struct Port {
    name: String,
    k1: bool,
}

/// Sets one port's flag. The driver restarts the port to apply it, so its link is gone for a few
/// seconds.
fn set_flag(name: &str, k1: bool) -> Result<()> {
    let flag = if k1 { "off" } else { "on" };
    as_root(Command::new("sudo").args(["ethtool", "--set-priv-flags", name, FLAG, flag]))
}

fn install_rule(file: &Path, rule: &str) -> Result<()> {
    let mut copy = tempfile::NamedTempFile::new().context("failed to write the udev rule")?;
    copy.write_all(rule.as_bytes())
        .context("failed to write the udev rule")?;
    as_root(
        Command::new("sudo")
            .args(["install", "-m", "644"])
            .arg(copy.path())
            .arg(file),
    )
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
        "# Written by `lum setup install disable-k1`; `lum setup uninstall disable-k1` removes it.\n\
         ACTION==\"add\", SUBSYSTEM==\"net\", DRIVERS==\"{DRIVER}\", \
         RUN+=\"{} --set-priv-flags $name {FLAG} on\"\n",
        ethtool.display()
    ))
}

/// Whether the rule file runs the wanted command, ignoring comments and blank lines so a header
/// change from an older lum is not treated as drift.
fn rule_matches(existing: &str, wanted: &str) -> bool {
    fn active_lines(text: &str) -> Vec<&str> {
        text.lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect()
    }
    active_lines(existing) == active_lines(wanted)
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
