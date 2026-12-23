use anyhow::{Context, Result, bail};

use super::catalog::ToolSpec;
use crate::github::GitHubRelease;

#[derive(Debug)]
pub(crate) struct Artifact {
    pub version: String,
    pub release_tag: String,
    pub asset_name: String,
    pub download_url: String,
    pub archive_type: ArchiveType,
    pub binary_path: String,
    pub checksum_sha256: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ArchiveType {
    Binary,
    Zip,
    TarGz,
    TarXz,
}

pub(crate) fn artifact_for_release(spec: &ToolSpec, release: &GitHubRelease) -> Result<Artifact> {
    let tag = release.tag_name.as_deref().unwrap_or_default().trim();
    let version = release_version(spec, release)?;
    let build = spec
        .build()
        .with_context(|| format!("{} has no build for this platform", spec.name))?;
    let asset_name = build.asset.replace("{version}", &version);
    let asset = release
        .assets
        .iter()
        .find(|a| a.name == asset_name)
        .with_context(|| format!("release asset {asset_name} not found"))?;
    Ok(Artifact {
        version,
        release_tag: tag.to_owned(),
        asset_name: asset.name.clone(),
        download_url: asset.browser_download_url.clone(),
        archive_type: detect_archive_type(&asset.name),
        binary_path: installed_filename(spec.binary),
        checksum_sha256: asset.sha256().map(str::to_owned),
    })
}

fn release_version(spec: &ToolSpec, release: &GitHubRelease) -> Result<String> {
    let tag = release.tag_name.as_deref().unwrap_or_default().trim();
    let name = release.name.as_deref().unwrap_or_default().trim();
    let value = tag.trim_start_matches('v').to_owned();
    if !value.is_empty() {
        Ok(value)
    } else if !name.is_empty() {
        Ok(name.trim_start_matches('v').to_owned())
    } else {
        bail!(
            "release metadata for {} is missing a version tag",
            spec.name
        )
    }
}

pub(crate) fn detect_archive_type(name: &str) -> ArchiveType {
    if name.ends_with(".tar.gz") {
        ArchiveType::TarGz
    } else if name.ends_with(".tar.xz") {
        ArchiveType::TarXz
    } else if name.ends_with(".zip") {
        ArchiveType::Zip
    } else {
        ArchiveType::Binary
    }
}

pub(crate) fn installed_filename(binary: &str) -> String {
    if cfg!(windows) && !binary.to_ascii_lowercase().ends_with(".exe") {
        format!("{binary}.exe")
    } else {
        binary.to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tools::catalog::Build;

    const TOOL: ToolSpec = ToolSpec {
        name: "tool",
        binary: "tool",
        description: "",
        version_args: &[],
        owner: "owner",
        repo: "repo",
        builds: &[Build {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            asset: "tool-{version}.tar.gz",
            note: None,
        }],
        keep_folder: false,
        vscode_extension: None,
    };

    fn release(asset: serde_json::Value) -> GitHubRelease {
        serde_json::from_value(serde_json::json!({ "tag_name": "v1.2.3", "assets": [asset] }))
            .unwrap()
    }

    #[test]
    fn a_release_gives_the_asset_and_its_checksum() {
        let artifact = artifact_for_release(
            &TOOL,
            &release(serde_json::json!({
                "name": "tool-1.2.3.tar.gz",
                "browser_download_url": "https://example.com/tool",
                "digest": "sha256:abc123"
            })),
        )
        .unwrap();

        assert_eq!(artifact.version, "1.2.3");
        assert_eq!(artifact.archive_type, ArchiveType::TarGz);
        assert_eq!(artifact.checksum_sha256.as_deref(), Some("abc123"));
    }

    #[test]
    fn a_release_without_the_asset_is_an_error() {
        let error = artifact_for_release(
            &TOOL,
            &release(serde_json::json!({
                "name": "tool-1.2.3-windows.zip",
                "browser_download_url": "https://example.com/tool"
            })),
        )
        .unwrap_err();

        assert!(error.to_string().contains("tool-1.2.3.tar.gz not found"));
    }
}
