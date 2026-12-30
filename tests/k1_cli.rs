//! `lum setup`'s `disable-k1` item end to end, against a fake root directory, `ethtool` and `sudo`,
//! so nothing on the real machine changes.

use assert_cmd::Command;
use predicates::str::contains;

#[test]
fn k1_is_only_under_setup() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["k1", "off"])
        .assert()
        .code(2)
        .stderr(contains("unrecognized subcommand 'k1'"));
}

#[cfg(not(target_os = "linux"))]
#[test]
fn k1_is_unavailable_off_linux() {
    Command::cargo_bin("lum")
        .unwrap()
        .args(["setup", "status", "disable-k1"])
        .assert()
        .success()
        .stdout(contains("unavailable (only supported on Linux)"));
    Command::cargo_bin("lum")
        .unwrap()
        .args(["setup", "install", "disable-k1", "--yes"])
        .assert()
        .code(1)
        .stderr(contains("only supported on Linux"));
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

        fn setup(&self, args: &[&str]) -> Assert {
            let path = std::env::var("PATH").unwrap_or_default();
            let mut all = vec!["setup"];
            all.extend_from_slice(args);
            Command::cargo_bin("lum")
                .unwrap()
                .env("PATH", format!("{}:{path}", self.path("bin").display()))
                .env("XDG_STATE_HOME", self.path("state"))
                .env("LUM_K1_ROOT", self.dir.path())
                .args(&all)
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
    fn install_switches_k1_off_now_and_at_boot() {
        let fake = Fake::new();
        fake.setup(&["install", "disable-k1", "--yes"])
            .success()
            .stdout(contains("set eth0 to K1 off"))
            .stdout(contains("installed "));
        assert_eq!(fake.flag(), "on");
        let rule = fs::read_to_string(fake.rule()).unwrap();
        assert_eq!(
            rule.lines().next().unwrap(),
            "# Written by `lum setup install disable-k1`; `lum setup uninstall disable-k1` removes it."
        );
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
    fn install_again_leaves_the_port_alone() {
        let fake = Fake::new();
        fake.setup(&["install", "disable-k1", "--yes"]).success();
        assert_eq!(fake.as_root().len(), 2, "the port and the rule");
        fake.setup(&["install", "disable-k1", "--yes"])
            .success()
            .stdout("• disable-k1: up to date\n");
        assert!(fake.as_root().is_empty());
    }

    #[test]
    fn install_adds_the_rule_without_a_restart_when_k1_is_off_already() {
        let fake = Fake::new();
        fs::write(fake.path("flag"), "on").unwrap();
        fake.setup(&["install", "disable-k1", "--yes"]).success();
        assert!(fake.rule().exists());
        let ran = fake.as_root();
        assert!(
            ran.len() == 1 && ran[0].starts_with("install "),
            "only the rule: {ran:?}"
        );
    }

    #[test]
    fn uninstall_undoes_install() {
        let fake = Fake::new();
        fake.setup(&["install", "disable-k1", "--yes"]).success();
        fake.setup(&["uninstall", "disable-k1", "--yes"])
            .success()
            .stdout(contains("set eth0 to K1 on"));
        assert_eq!(fake.flag(), "off");
        assert!(!fake.rule().exists());
    }

    #[test]
    fn install_stops_when_sudo_refuses() {
        let fake = Fake::new();
        fake.script("sudo", "exit 1");
        fake.setup(&["install", "disable-k1", "--yes"])
            .code(1)
            .stderr(contains("failed"));
        assert_eq!(fake.flag(), "off");
        assert!(!fake.rule().exists());
    }

    #[test]
    fn status_shows_the_state_and_the_damaged_packets() {
        let fake = Fake::new();
        let counts = "eth0: 7 packets arrived damaged and 1000 intact since boot\n";
        fake.setup(&["status", "disable-k1"])
            .success()
            .stdout(contains("State:             not installed"))
            .stdout(contains("K1: on\nAt boot: driver default\n"))
            .stdout(contains(counts))
            .stdout(contains("• disable-k1: would set eth0 to K1 off"))
            .stdout(contains("• disable-k1: would install "));
        fake.setup(&["install", "disable-k1", "--yes"]).success();
        fake.setup(&["status", "disable-k1"])
            .success()
            .stdout(contains("State:             installed"))
            .stdout(contains("K1: off\nAt boot: off\n"))
            .stdout(contains(counts))
            .stdout(contains("• disable-k1: up to date\n"));
    }

    #[test]
    fn update_finishes_a_partial_install() {
        let fake = Fake::new();
        fake.setup(&["install", "disable-k1", "--yes"]).success();
        fs::remove_file(fake.rule()).unwrap();
        fake.setup(&["status", "disable-k1"])
            .success()
            .stdout(contains("State:             outdated"));
        fake.setup(&["update", "disable-k1", "--yes"])
            .success()
            .stdout(contains("installed "));
        assert!(fake.rule().exists());
    }

    #[test]
    fn the_old_k1_name_is_not_an_item_name() {
        let fake = Fake::new();
        fake.setup(&["status", "k1"])
            .code(1)
            .stderr(contains("unknown name \"k1\""))
            .stderr(contains("disable-k1"));
        assert!(fake.as_root().is_empty());
    }

    #[test]
    fn only_the_rule_lines_decide_whether_the_boot_rule_matches() {
        let fake = Fake::new();
        fake.setup(&["install", "disable-k1", "--yes"]).success();
        fake.as_root();
        let action = fs::read_to_string(fake.rule())
            .unwrap()
            .lines()
            .last()
            .unwrap()
            .to_owned();
        let legacy = format!("# Written by `lum k1 off`; `lum k1 on` removes it.\n{action}\n");
        fs::write(fake.rule(), &legacy).unwrap();

        fake.setup(&["status", "disable-k1"])
            .success()
            .stdout(contains("State:             installed"))
            .stdout(contains("• disable-k1: up to date\n"));
        fake.setup(&["update", "disable-k1", "--yes"])
            .success()
            .stdout("• disable-k1: up to date\n");
        assert!(fake.as_root().is_empty());
        assert_eq!(fs::read_to_string(fake.rule()).unwrap(), legacy);

        fs::write(
            fake.rule(),
            "# comment only is not enough\nACTION==\"add\", SUBSYSTEM==\"net\", RUN+=\"false\"\n",
        )
        .unwrap();
        fake.setup(&["status", "disable-k1"])
            .success()
            .stdout(contains("State:             outdated"))
            .stdout(contains("• disable-k1: would update "));
    }

    #[test]
    fn a_driver_without_the_flag_cannot_be_switched() {
        let fake = Fake::new();
        fake.script(
            "ethtool",
            r#"printf 'Private flags for %s:\ns0ix-enabled: on\n' "$2""#,
        );
        fake.setup(&["status", "disable-k1"])
            .success()
            .stdout(contains(
                "State:             unavailable (no network port here",
            ));
        for args in [
            &["install", "disable-k1", "--yes"][..],
            &["uninstall", "disable-k1", "--yes"],
        ] {
            fake.setup(args)
                .code(1)
                .stderr(contains("no network port here"));
        }
        assert!(fake.as_root().is_empty());
    }
}
