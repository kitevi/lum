//! `ctagapult`: a VS Code extension of lum's own. See `README.md` and ADR-0052.

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};

use crate::{
    items::{INSTALL, Item, NOT_INSTALLED, Run, State, UNINSTALL, UPDATE},
    tools::vscode::{NO_CODE, RELOAD, find_code, give, installed_version, take},
};

pub(crate) struct Ctagapult;

const ID: &str = "kitevi.ctagapult";

/// The extension's folder. The manifest has `NO_VERSION` where its version goes.
const FILES: [(&str, &str); 4] = [
    ("package.json", include_str!("ctagapult/package.json")),
    ("README.md", include_str!("ctagapult/README.md")),
    ("extension.js", include_str!("ctagapult/extension.js")),
    ("icon.svg", include_str!("ctagapult/icon.svg")),
];
const NO_VERSION: &str = r#""version": "0.0.0""#;

impl Item for Ctagapult {
    fn name(&self) -> &'static str {
        "ctagapult"
    }

    fn category(&self) -> &'static str {
        "extension"
    }

    fn description(&self) -> &'static str {
        "VS Code extension: Ctrl+click to definitions without a language server"
    }

    fn state(&self) -> Result<State> {
        let Some(code) = find_code() else {
            return Ok(State::Unavailable(NO_CODE.into()));
        };
        Ok(match installed_version(&code, ID)? {
            None => State::NotInstalled,
            Some(installed) if installed == version() => State::Installed,
            Some(_) => State::Outdated,
        })
    }

    fn install(&self, run: &mut Run) -> Result<()> {
        let code = find_code().context(NO_CODE)?;
        let installed = installed_version(&code, ID)?;
        let version = version();
        if !run.force && installed.as_ref() == Some(&version) {
            return Ok(());
        }
        let verb = if installed.is_some() { UPDATE } else { INSTALL };
        run.step(verb, "", || {
            let with_version = format!(r#""version": "{version}""#);
            give(
                &code,
                FILES.map(|(path, text)| (path, text.replace(NO_VERSION, &with_version))),
            )
        })?;
        if installed.is_some() {
            run.follow_up(RELOAD);
        }
        Ok(())
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let code = find_code().context(NO_CODE)?;
        ensure!(installed_version(&code, ID)?.is_some(), NOT_INSTALLED);
        run.step(UNINSTALL, "", || take(&code, ID))
    }
}

/// Made from the files, so that VS Code itself says whether it has these.
fn version() -> String {
    let mut hash = Sha256::new();
    for (_, text) in FILES {
        hash.update(text);
    }
    let [a, b, c, d, ..] = <[u8; 32]>::from(hash.finalize());
    format!("1.0.{}", u32::from_be_bytes([a, b, c, d]))
}
