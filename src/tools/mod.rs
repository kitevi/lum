pub(crate) mod catalog;
mod install;
mod platform;
mod state;
mod version;
pub(crate) mod vscode;

use std::path::Path;

use anyhow::{Result, ensure};

use crate::items::{DELETE, Item, NOT_INSTALLED, Run, State, field};
use catalog::ToolSpec;

impl Item for ToolSpec {
    fn name(&self) -> &'static str {
        self.name
    }

    fn category(&self) -> &'static str {
        "tool"
    }

    fn description(&self) -> &'static str {
        self.description
    }

    fn state(&self) -> Result<State> {
        let status = state::local_status(self)?;
        Ok(match (status.managed, status.exists) {
            (true, true) => State::Installed,
            (true, false) => State::Missing,
            (false, true) => State::Unmanaged,
            (false, false) => State::NotInstalled,
        })
    }

    fn version(&self) -> Result<Option<String>> {
        let status = state::local_status(self)?;
        Ok(status.effective_version().map(str::to_owned))
    }

    fn status(&self) -> Result<()> {
        let status = state::local_status(self)?;
        field("State:", self.state()?);
        field(
            "Installed version:",
            status.effective_version().unwrap_or("-"),
        );
        let latest = resolve_latest(self).map_or_else(
            |error| format!("unknown ({error:#})"),
            |artifact| artifact.version,
        );
        field("Latest version:", latest);
        field("Path:", status.path.display());
        if let Some(extension) = &self.vscode_extension {
            field("VS Code extension:", vscode::status(extension));
        }
        Ok(())
    }

    fn install(&self, run: &mut Run) -> Result<()> {
        let status = state::local_status(self)?;
        if status.exists && !status.managed {
            run.may_replace(&status.path)?;
        }
        let artifact = resolve_latest(self)?;
        let current = status.effective_version();
        let outdated = match current {
            Some(current) if !run.force => {
                version::compare_versions(current, &artifact.version)?.is_lt()
            }
            _ => true,
        };
        if outdated {
            run.release(current, &artifact.version, &status.path, || {
                install::install_artifact(self, &artifact)
            })?;
            let note = self.build().and_then(|build| build.note);
            if let Some(note) = note.filter(|_| current.is_none()) {
                run.note(note);
            }
        }
        vscode::sync(self, &artifact, run);
        Ok(())
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let status = state::local_status(self)?;
        ensure!(status.managed, NOT_INSTALLED);
        let mut gone = status.path.display().to_string();
        if self.keep_folder {
            gone += &format!(" and {}", state::tool_folder(self)?.display());
        }
        run.step(DELETE, gone, || install::uninstall(self))?;
        vscode::uninstall(self, &status.stored_version.unwrap_or_default(), run);
        Ok(())
    }
}

fn resolve_latest(spec: &ToolSpec) -> Result<platform::Artifact> {
    if let Ok(path) = std::env::var(catalog::test_env(spec, "ARTIFACT")) {
        let asset_name = Path::new(&path)
            .file_name()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        return Ok(platform::Artifact {
            version: "0.0.1".into(),
            release_tag: "v0.0.1".into(),
            archive_type: platform::detect_archive_type(&asset_name),
            asset_name,
            download_url: path,
            binary_path: platform::installed_filename(spec.binary),
            checksum_sha256: None,
        });
    }
    let release = crate::github::latest_release(spec.owner, spec.repo)?;
    platform::artifact_for_release(spec, &release)
}
