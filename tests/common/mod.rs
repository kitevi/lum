//! A home folder for lum to work in, with stand-ins for the programs it runs.
#![allow(dead_code)] // Not every test file needs all of it.

use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

use assert_cmd::{Command, assert::Assert};
use tempfile::TempDir;

/// A home folder. `PATH` is its `bin`, and Homebrew is in its `brew`.
pub struct Home(TempDir);

impl Home {
    pub fn new() -> Self {
        Self(TempDir::new().unwrap())
    }

    pub fn path(&self, path: &str) -> PathBuf {
        self.0.path().join(path)
    }

    pub fn put(&self, path: &str, text: &str) {
        let path = self.path(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub fn read(&self, path: &str) -> String {
        fs::read_to_string(self.path(path)).unwrap_or_default()
    }

    /// A program that notes how it was called and goes on with `script`.
    pub fn program(&self, path: &str, script: &str) {
        let name = path.rsplit('/').next().unwrap();
        let note = format!("echo \"{name} $*\" >> \"$HOME/calls\"");
        self.put(
            path,
            &format!("#!/bin/sh\nPATH=/usr/bin:/bin\n{note}\n{script}\n"),
        );
        fs::set_permissions(self.path(path), fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// How the programs were called since the last look.
    pub fn calls(&self) -> Vec<String> {
        let calls = self.read("calls").lines().map(str::to_owned).collect();
        let _ = fs::remove_file(self.path("calls"));
        calls
    }

    /// Run lum, with nothing of this machine's own environment.
    pub fn lum(&self, args: &[&str]) -> Assert {
        Command::cargo_bin("lum")
            .unwrap()
            .env_clear()
            .env("HOME", self.0.path())
            .env("PATH", self.path("bin"))
            .env("HOMEBREW_PREFIX", self.path("brew"))
            .args(args)
            .assert()
    }
}
