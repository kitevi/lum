//! Running external programs.

use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};

/// Run a program quietly and return what it prints, failing with its error output.
pub(crate) fn run_tool(command: &mut Command) -> Result<String> {
    let program = command.get_program().to_string_lossy().into_owned();
    let output = command
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("failed to run {program}"))?;
    if !output.status.success() {
        bail!(
            "{program} failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Run a program that shows its progress itself, and may ask for a password.
pub(crate) fn run_in_terminal(name: &str, command: &mut Command) -> Result<()> {
    tracing::info!(?command, "running in the terminal");
    let status = command
        .status()
        .with_context(|| format!("failed to run {name}"))?;
    ensure!(status.success(), "{name} failed");
    Ok(())
}
