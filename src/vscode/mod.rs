//! lum's own VS Code extensions: Ctagapult and Blood's syntax highlighting.
//!
//! Ctagapult is packaged from files bundled in the binary. Blood's grammar tracks upstream's
//! release through a cached check (see blood.rs). VS Code says which version it has, so lum
//! keeps no other record of it.

use std::{
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use zip::{ZipWriter, write::SimpleFileOptions};

use crate::{
    items::{INSTALL, Intent, Item, NOT_INSTALLED, Plan, Run, State, UNINSTALL, UPDATE},
    process::run_tool,
};

mod blood;
pub(crate) use blood::BLOOD;

pub(crate) const NO_CODE: &str = "VS Code's `code` is not on PATH";

/// An open window says nothing itself.
pub(crate) const RELOAD: &str = "Open VS Code windows keep the old one until they are reloaded.";

/// A VS Code extension bundled in lum, installed from the files it is made of.
pub(crate) struct Extension {
    name: &'static str,
    id: &'static str,
    description: &'static str,
    files: &'static [(&'static str, &'static str)],
}

pub(crate) static CTAGAPULT: Extension = Extension {
    name: "ctagapult",
    id: "kitevi.ctagapult",
    description: "VS Code extension: Ctrl+click to definitions without a language server",
    files: &[
        ("package.json", include_str!("ctagapult/package.json")),
        ("README.md", include_str!("ctagapult/README.md")),
        ("extension.js", include_str!("ctagapult/extension.js")),
        ("icon.svg", include_str!("ctagapult/icon.svg")),
    ],
};

impl Extension {
    fn file(&self, wanted: &str) -> &'static str {
        self.files
            .iter()
            .find_map(|(path, text)| (*path == wanted).then_some(*text))
            .unwrap_or_else(|| panic!("{} has no {wanted}", self.name))
    }

    /// The extension's SemVer version plus a hash of its bundled files. VS Code keeps build
    /// metadata in the version string, and a change to any bundled file changes the hash.
    fn bundled_version(&self) -> Result<String> {
        let manifest: serde_json::Value = serde_json::from_str(self.file("package.json"))
            .context("failed to parse bundled package.json")?;
        let base = manifest["version"]
            .as_str()
            .context("bundled package.json has no version")?;
        let mut hash = Sha256::new();
        for (_, text) in self.files {
            hash.update(text);
        }
        let digest = hash.finalize();
        let hex: String = digest[..4]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        Ok(format!("{base}+sha{hex}"))
    }

    fn packaged(&self, version: &str) -> Result<Vec<(&'static str, String)>> {
        self.files
            .iter()
            .map(|(path, text)| {
                if *path == "package.json" {
                    let mut manifest: serde_json::Value = serde_json::from_str(text)
                        .context("failed to parse bundled package.json")?;
                    manifest["version"] = version.into();
                    Ok((*path, serde_json::to_string_pretty(&manifest)?))
                } else {
                    Ok((*path, (*text).to_owned()))
                }
            })
            .collect()
    }
}

impl Item for Extension {
    fn name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> &'static str {
        "extension"
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn state(&self) -> Result<State> {
        let Some(code) = find_code() else {
            return Ok(State::Unavailable(NO_CODE.into()));
        };
        let bundled = self.bundled_version()?;
        Ok(match installed_version(&code, self.id)? {
            None => State::NotInstalled,
            Some(installed) if installed == bundled => State::Installed,
            Some(_) => State::Outdated,
        })
    }

    fn version(&self) -> Result<Option<String>> {
        let Some(code) = find_code() else {
            return Ok(None);
        };
        installed_version(&code, self.id)
    }

    fn plan(&'static self, _intent: Intent, force: bool) -> Result<Plan> {
        let code = find_code().context(NO_CODE)?;
        let installed = installed_version(&code, self.id)?;
        let version = self.bundled_version()?;
        let mut plan = Plan::new();
        if !force && installed.as_ref() == Some(&version) {
            return Ok(plan);
        }
        let verb = if installed.is_some() { UPDATE } else { INSTALL };
        let files = self.packaged(&version)?;
        let act = move |_: &mut Run| give(&code, files);
        if installed.is_some() {
            plan.step_follow_up(verb, "", RELOAD, act);
        } else {
            plan.step(verb, "", act);
        }
        Ok(plan)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let code = find_code().context(NO_CODE)?;
        ensure!(installed_version(&code, self.id)?.is_some(), NOT_INSTALLED);
        run.step(UNINSTALL, "", || take(&code, self.id))
    }
}

pub(crate) fn find_code() -> Option<PathBuf> {
    which::which("code").ok()
}

/// VS Code lists its extensions as `publisher.name@version`, one per line.
pub(crate) fn installed_version(code: &Path, wanted: &str) -> Result<Option<String>> {
    let list = run_tool(Command::new(code).args(["--list-extensions", "--show-versions"]))?;
    Ok(list.lines().find_map(|line| {
        let (id, version) = line.trim().split_once('@')?;
        id.eq_ignore_ascii_case(wanted).then(|| version.to_owned())
    }))
}

pub(crate) fn take(code: &Path, extension: &str) -> Result<()> {
    run_tool(Command::new(code).args(["--uninstall-extension", extension])).map(drop)
}

/// Give VS Code the extension that these files make, by their path in its folder, in place of any
/// other version of it.
pub(crate) fn give(
    code: &Path,
    files: impl IntoIterator<Item = (impl AsRef<str>, impl AsRef<[u8]>)>,
) -> Result<()> {
    let work = tempfile::Builder::new().prefix("lum-vscode-").tempdir()?;
    let vsix = work.path().join("extension.vsix");
    // The package `code` installs is a zip with the files in `extension/`.
    let mut zip = ZipWriter::new(fs::File::create(&vsix)?);
    for (path, contents) in files {
        let path = format!("extension/{}", path.as_ref());
        zip.start_file(path, SimpleFileOptions::default())?;
        zip.write_all(contents.as_ref())?;
    }
    zip.finish()?;
    run_tool(
        Command::new(code)
            .arg("--install-extension")
            .arg(&vsix)
            // Without it, `code` keeps a newer version and still exits with 0.
            .arg("--force"),
    )?;
    Ok(())
}
