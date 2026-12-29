//! lum's own VS Code extensions: Ctagapult and Blood's syntax highlighting.
//!
//! lum packages each extension from files bundled in the binary. Its manifest carries a real
//! SemVer version, with build metadata naming its provenance and a hash of the bundled files.
//! VS Code itself then says which version it has, so lum keeps no record of it.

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

pub(crate) const NO_CODE: &str = "VS Code's `code` is not on PATH";

/// An open window says nothing itself.
pub(crate) const RELOAD: &str = "Open VS Code windows keep the old one until they are reloaded.";

/// The Blood release whose extension files are bundled.
const BLOOD_RELEASE: &str = "blood.0.0.26";

/// A VS Code extension bundled in lum, installed from the files it is made of.
pub(crate) struct Extension {
    name: &'static str,
    id: &'static str,
    description: &'static str,
    provenance: Option<&'static str>,
    files: &'static [(&'static str, &'static str)],
}

pub(crate) static CTAGAPULT: Extension = Extension {
    name: "ctagapult",
    id: "kitevi.ctagapult",
    description: "VS Code extension: Ctrl+click to definitions without a language server",
    provenance: None,
    files: &[
        ("package.json", include_str!("ctagapult/package.json")),
        ("README.md", include_str!("ctagapult/README.md")),
        ("extension.js", include_str!("ctagapult/extension.js")),
        ("icon.svg", include_str!("ctagapult/icon.svg")),
    ],
};

pub(crate) static BLOOD: Extension = Extension {
    name: "blood",
    id: "anomalyco.blood",
    description: "VS Code extension: Blood syntax highlighting",
    provenance: Some(BLOOD_RELEASE),
    files: &[
        ("package.json", include_str!("blood/package.json")),
        ("README.md", include_str!("blood/README.md")),
        ("LICENSE", include_str!("blood/LICENSE")),
        (
            "blood.tmLanguage.json",
            include_str!("blood/blood.tmLanguage.json"),
        ),
        (
            "language-configuration.json",
            include_str!("blood/language-configuration.json"),
        ),
        ("icon.svg", include_str!("blood/icon.svg")),
    ],
};

impl Extension {
    fn file(&self, wanted: &str) -> &'static str {
        self.files
            .iter()
            .find_map(|(path, text)| (*path == wanted).then_some(*text))
            .unwrap_or_else(|| panic!("{} has no {wanted}", self.name))
    }

    /// The extension's real SemVer version, plus build metadata naming its provenance and the
    /// files it is made of. VS Code keeps build metadata in the version string, and a change to
    /// any bundled file changes the hash.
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
        let mut version = base.to_owned();
        version.push('+');
        if let Some(provenance) = self.provenance {
            version.push_str(provenance);
            version.push('.');
        }
        version.push_str("sha");
        version.push_str(&hex);
        Ok(version)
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
