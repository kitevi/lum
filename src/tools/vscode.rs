//! The VS Code extension in a tool's repository, which lum installs along with the tool.
//!
//! lum packages it from the tool's release and gives it the release's version. VS Code itself
//! then says which release it has, so lum keeps no record of it.

use std::{
    cmp::Ordering,
    fs,
    io::Write as _,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};
use zip::{ZipWriter, write::SimpleFileOptions};

use super::catalog::{ToolSpec, VsCodeExtension, test_env};
use super::platform::Artifact;
use super::version::compare_versions;
use crate::{
    apps::run_tool,
    items::{INSTALL, Run, UNINSTALL, UPDATE},
};

pub(crate) const NO_CODE: &str = "VS Code's `code` is not on PATH";

/// An open window says nothing itself.
pub(crate) const RELOAD: &str = "Open VS Code windows keep the old one until they are reloaded.";

/// lum's icon in the extension's folder, under a name that upstream will not use.
const ICON: &str = "lum-icon.svg";

/// Bring the tool's extension to the release of `artifact`.
pub(crate) fn sync(spec: &ToolSpec, artifact: &Artifact, run: &mut Run) {
    if let Some(extension) = &spec.vscode_extension {
        warn(spec, bring_to(spec, extension, artifact, run));
    }
}

/// Remove the extension that came with `version` of the tool.
pub(crate) fn uninstall(spec: &ToolSpec, version: &str, run: &mut Run) {
    if let Some(extension) = &spec.vscode_extension {
        warn(spec, remove(extension, version, run));
    }
}

/// How VS Code has the extension, for `status`.
pub(crate) fn status(extension: &VsCodeExtension) -> String {
    let Some(code) = find_code() else {
        return format!("unavailable, {NO_CODE}");
    };
    match installed_version(&code, extension.id) {
        Ok(Some(version)) => format!("installed ({version})"),
        Ok(None) => "not installed".into(),
        Err(error) => format!("unknown ({error:#})"),
    }
}

/// The tool itself is done by now, so a failure is only a warning.
fn warn(spec: &ToolSpec, outcome: Result<()>) {
    if let Err(error) = outcome {
        eprintln!(
            "warning: {}'s VS Code extension was left as it is: {error:#}",
            spec.name
        );
        tracing::warn!(tool = spec.name, error = ?error, "failed to change the VS Code extension");
    }
}

fn bring_to(
    spec: &ToolSpec,
    extension: &VsCodeExtension,
    artifact: &Artifact,
    run: &mut Run,
) -> Result<()> {
    let Some(code) = find_code() else {
        run.note(format!("Its VS Code extension is left out: {NO_CODE}."));
        return Ok(());
    };
    let version = &artifact.version;
    let installed = installed_version(&code, extension.id)?;
    if let Some(installed) = &installed
        && !run.force
    {
        match compare_versions(installed, version)? {
            Ordering::Less => {}
            Ordering::Equal => return Ok(()),
            // lum only gives it the tool's version, so this one came from elsewhere.
            Ordering::Greater => {
                run.note(format!(
                    "Its VS Code extension {installed} is newer than {version} and stays; `lum packages install {} --force` replaces it.",
                    spec.name
                ));
                return Ok(());
            }
        }
    }
    let (verb, what) = match &installed {
        Some(old) => (UPDATE, format!("{old} -> {version}")),
        None => (INSTALL, version.clone()),
    };
    run.step(verb, format!("its VS Code extension {what}"), || {
        let mut files = fetch(spec, extension, artifact)?;
        for (path, contents) in &mut files {
            if path == "package.json" {
                *contents = manifest(extension, contents, version)?;
            }
        }
        files.push((ICON.into(), extension.icon.into()));
        give(&code, files)
    })?;
    if installed.is_some() {
        run.follow_up(RELOAD);
    }
    Ok(())
}

fn remove(extension: &VsCodeExtension, version: &str, run: &mut Run) -> Result<()> {
    let Some(code) = find_code() else {
        run.note(format!(
            "Its VS Code extension is left as it is: {NO_CODE}."
        ));
        return Ok(());
    };
    let Some(installed) = installed_version(&code, extension.id)? else {
        return Ok(());
    };
    if compare_versions(&installed, version)?.is_gt() {
        run.note(format!(
            "Its VS Code extension {installed} is newer than {version} and stays."
        ));
        return Ok(());
    }
    run.step(UNINSTALL, "its VS Code extension", || {
        take(&code, extension.id)
    })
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

/// The extension's files at the tool's release, by their path in its folder.
fn fetch(
    spec: &ToolSpec,
    extension: &VsCodeExtension,
    artifact: &Artifact,
) -> Result<Vec<(String, Vec<u8>)>> {
    let Some(folder) = std::env::var_os(test_env(spec, "EXTENSION")) else {
        return crate::github::folder(
            spec.owner,
            spec.repo,
            &artifact.release_tag,
            extension.folder,
        );
    };
    fs::read_dir(folder)?
        .map(|entry| {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            Ok((name, fs::read(entry.path())?))
        })
        .collect()
}

/// Give VS Code the extension that these files make, by their path in its folder, in place of any
/// other version of it.
pub(crate) fn give(
    code: &Path,
    files: impl IntoIterator<Item = (impl AsRef<str>, impl AsRef<[u8]>)>,
) -> Result<()> {
    let work = tempfile::Builder::new().prefix("lum-tools-").tempdir()?;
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

/// The extension's manifest with the tool's version in place of upstream's, which no release
/// of the tool changes, and with an icon.
fn manifest(extension: &VsCodeExtension, upstream: &[u8], version: &str) -> Result<Vec<u8>> {
    let mut manifest: serde_json::Value =
        serde_json::from_slice(upstream).context("failed to parse its package.json")?;
    let text = |key: &str| manifest[key].as_str().unwrap_or_default();
    let id = format!("{}.{}", text("publisher"), text("name"));
    ensure!(
        id.eq_ignore_ascii_case(extension.id),
        "{} holds {id} now, not {}",
        extension.folder,
        extension.id
    );
    ensure!(
        manifest.get("main").is_none() && manifest.get("browser").is_none(),
        "{id} runs code now, which lum would have to build"
    );
    manifest["version"] = version.into();
    if manifest.get("icon").is_none() {
        manifest["icon"] = ICON.into();
    }
    Ok(serde_json::to_vec_pretty(&manifest)?)
}
