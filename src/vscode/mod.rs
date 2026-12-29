//! `lum vscode`: Ctagapult, a VS Code extension of lum's own. See `README.md` and ADR-0052.

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

use crate::{
    cli::VscodeCommand,
    tools::vscode::{NO_CODE, find_code, give, installed_version},
};

const ID: &str = "kitevi.ctagapult";

/// The extension's folder. The manifest has `NO_VERSION` where its version goes.
const FILES: [(&str, &str); 3] = [
    ("package.json", include_str!("ctagapult/package.json")),
    ("extension.js", include_str!("ctagapult/extension.js")),
    ("icon.svg", include_str!("ctagapult/icon.svg")),
];
const NO_VERSION: &str = r#""version": "0.0.0""#;

pub fn run(command: VscodeCommand) -> Result<()> {
    match command {
        VscodeCommand::Install { dry_run } => install(dry_run),
    }
}

fn install(dry_run: bool) -> Result<()> {
    let code = find_code().context(NO_CODE)?;
    let installed = installed_version(&code, ID)?;
    let version = version();
    if installed.as_ref() == Some(&version) {
        println!("\u{2022} Ctagapult: up to date");
        return Ok(());
    }
    let (done, would) = if installed.is_some() {
        ("Updated", "update")
    } else {
        ("Installed", "install")
    };
    if dry_run {
        println!("\u{2022} Ctagapult: would {would}");
        return Ok(());
    }
    let with_version = format!(r#""version": "{version}""#);
    give(
        &code,
        FILES.map(|(path, text)| (path, text.replace(NO_VERSION, &with_version))),
    )?;
    println!("\u{2713} {done} Ctagapult");
    if installed.is_some() {
        println!("Note: reload open VS Code windows to use it. They keep the old one until then.");
    }
    Ok(())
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
