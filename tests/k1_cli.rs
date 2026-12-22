//! `lum k1` end to end, against a fake root directory, `ethtool` and `sudo`, so nothing on the
//! real machine changes.

use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn k1_help_lists_its_commands() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["k1", "--help"])
        .assert()
        .success()
        .stdout(contains("Usage: lum k1 <SUBCOMMAND>"))
        .stdout(contains("  off "))
        .stdout(contains("  on "))
        .stdout(contains("  status "));
}

#[cfg(not(target_os = "linux"))]
#[test]
fn k1_refuses_to_run_off_linux() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["k1", "status"])
        .assert()
        .code(1)
        .stderr(contains("lum k1 is only supported on Linux"));
}

#[cfg(target_os = "linux")]
mod on_linux {
    use std::{
        fs,
        os::unix::fs::{PermissionsExt, symlink},
        path::PathBuf,
    };

    use assert_cmd::assert::Assert;
    use tempfile::TempDir;

    use super::*;

    /// A machine with a Wi-Fi card and one e1000e port, eth0, that has K1 on.
    struct Fake {
        dir: TempDir,
    }

    impl Fake {
        fn new() -> Self {
            let fake = Self {
                dir: TempDir::new().unwrap(),
            };
            fs::create_dir_all(fake.path("bin")).unwrap();
            fs::create_dir_all(fake.path("etc/udev/rules.d")).unwrap();
            for (port, driver) in [("eth0", "e1000e"), ("wlan0", "iwlwifi")] {
                let port = fake.path("sys/class/net").join(port);
                fs::create_dir_all(port.join("device")).unwrap();
                fs::create_dir_all(port.join("statistics")).unwrap();
                let driver = format!("../../../bus/pci/drivers/{driver}");
                symlink(driver, port.join("device/driver")).unwrap();
                fs::write(port.join("statistics/rx_crc_errors"), "7\n").unwrap();
                fs::write(port.join("statistics/rx_packets"), "1000\n").unwrap();
            }
            fs::write(fake.path("flag"), "off").unwrap();
            fake.script("sudo", r#"echo "$*" >> "$LUM_K1_ROOT/log"; exec "$@""#);
            fake.script(
                "ethtool",
                r#"case "$1" in
  --show-priv-flags)
    printf 'Private flags for %s:\ns0ix-enabled: on\n' "$2"
    printf 'disable-k1  : %s\n' "$(cat "$LUM_K1_ROOT/flag")" ;;
  --set-priv-flags) printf %s "$4" > "$LUM_K1_ROOT/flag" ;;
esac"#,
            );
            fake
        }

        fn path(&self, relative: &str) -> PathBuf {
            self.dir.path().join(relative)
        }

        fn script(&self, name: &str, body: &str) {
            let path = self.path("bin").join(name);
            fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        }

        fn k1(&self, command: &str) -> Assert {
            let path = std::env::var("PATH").unwrap_or_default();
            Command::cargo_bin("lum")
                .unwrap()
                .env("PATH", format!("{}:{path}", self.path("bin").display()))
                .env("XDG_STATE_HOME", self.path("state"))
                .env("LUM_K1_ROOT", self.dir.path())
                .args(["k1", command])
                .assert()
        }

        /// The driver's flag: on while K1 is off.
        fn flag(&self) -> String {
            fs::read_to_string(self.path("flag")).unwrap()
        }

        fn rule(&self) -> PathBuf {
            self.path("etc/udev/rules.d/81-e1000e-disable-k1.rules")
        }

        /// What ran as root since the last call.
        fn as_root(&self) -> Vec<String> {
            let log = fs::read_to_string(self.path("log")).unwrap_or_default();
            let _ = fs::remove_file(self.path("log"));
            log.lines().map(str::to_owned).collect()
        }
    }

    #[test]
    fn off_switches_k1_off_now_and_at_boot() {
        let fake = Fake::new();
        fake.k1("off")
            .success()
            .stdout(contains("Restarting eth0"))
            .stdout(contains("K1 is off, now and at every boot."));
        assert_eq!(fake.flag(), "on");
        let rule = fs::read_to_string(fake.rule()).unwrap();
        let ethtool = fake.path("bin/ethtool");
        assert_eq!(
            rule.lines().last().unwrap(),
            format!(
                r#"ACTION=="add", SUBSYSTEM=="net", DRIVERS=="e1000e", RUN+="{} --set-priv-flags $name disable-k1 on""#,
                ethtool.display()
            )
        );
        let mode = fs::metadata(fake.rule()).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o644);
    }

    #[test]
    fn off_again_leaves_the_port_alone() {
        let fake = Fake::new();
        fake.k1("off").success();
        assert_eq!(fake.as_root().len(), 2, "the port and the rule");
        fake.k1("off").success();
        assert!(fake.as_root().is_empty());
    }

    #[test]
    fn off_adds_the_rule_without_a_restart_when_k1_is_off_already() {
        let fake = Fake::new();
        fs::write(fake.path("flag"), "on").unwrap();
        fake.k1("off").success();
        assert!(fake.rule().exists());
        let ran = fake.as_root();
        assert!(
            ran.len() == 1 && ran[0].starts_with("install "),
            "only the rule: {ran:?}"
        );
    }

    #[test]
    fn on_undoes_off() {
        let fake = Fake::new();
        fake.k1("off").success();
        fake.k1("on").success().stdout(contains("K1 is on"));
        assert_eq!(fake.flag(), "off");
        assert!(!fake.rule().exists());
    }

    #[test]
    fn off_stops_when_sudo_refuses() {
        let fake = Fake::new();
        fake.script("sudo", "exit 1");
        fake.k1("off").code(1).stderr(contains("failed"));
        assert_eq!(fake.flag(), "off");
        assert!(!fake.rule().exists());
    }

    #[test]
    fn status_shows_the_state_and_the_damaged_packets() {
        let fake = Fake::new();
        let counts = "eth0: 7 packets arrived damaged and 1000 intact since boot\n";
        fake.k1("status")
            .success()
            .stdout(format!("K1: on\nAt boot: driver default\n{counts}"));
        fake.k1("off").success();
        fake.k1("status")
            .success()
            .stdout(format!("K1: off\nAt boot: off\n{counts}"));
    }

    #[test]
    fn a_driver_without_the_flag_cannot_be_switched() {
        let fake = Fake::new();
        fake.script(
            "ethtool",
            r#"printf 'Private flags for %s:\ns0ix-enabled: on\n' "$2""#,
        );
        for command in ["off", "on"] {
            fake.k1(command)
                .code(1)
                .stderr(contains("no network port here"));
        }
        fake.k1("status")
            .success()
            .stdout(contains("K1: unavailable"));
        assert!(fake.as_root().is_empty());
    }
}
