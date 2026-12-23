use std::{fs, io, path::Path, time::Duration};

use anyhow::{Context, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Debug, Deserialize)]
pub(crate) struct GitHubRelease {
    pub tag_name: Option<String>,
    pub name: Option<String>,
    pub assets: Vec<GitHubAsset>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct GitHubAsset {
    pub name: String,
    pub browser_download_url: String,
    digest: Option<String>,
}

/// An entry of a repository's folder, as GitHub's contents API lists it.
#[derive(Debug, Deserialize)]
struct FolderEntry {
    name: String,
    /// None for a folder.
    download_url: Option<String>,
}

impl GitHubAsset {
    /// The SHA-256 GitHub computed when the asset was uploaded; older assets have none.
    pub(crate) fn sha256(&self) -> Option<&str> {
        self.digest.as_deref()?.strip_prefix("sha256:")
    }
}

/// Shared HTTP agent: connection and read-stall timeouts, no cap on total
/// transfer time so large archives can finish on slow links.
pub(crate) fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(format!("lum/{}", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_per_read(Some(Duration::from_secs(60)))
        .build()
        .into()
}

pub(crate) fn latest_release(owner: &str, repo: &str) -> Result<GitHubRelease> {
    let url = format!("https://api.github.com/repos/{owner}/{repo}/releases/latest");
    agent()
        .get(&url)
        .call()
        .with_context(|| format!("failed to query GitHub API for {owner}/{repo}"))?
        .body_mut()
        .read_json()
        .with_context(|| format!("failed to parse GitHub release for {owner}/{repo}"))
}

/// The SHA of the newest commit of the repository's default branch.
pub(crate) fn latest_commit(owner: &str, repo: &str) -> Result<String> {
    let url = format!("https://api.github.com/repos/{owner}/{repo}/commits/HEAD");
    let reply = agent()
        .get(&url)
        // Just the SHA, not the commit with every file it touched.
        .header("Accept", "application/vnd.github.sha")
        .call()
        .with_context(|| format!("failed to query GitHub API for {owner}/{repo}"))?
        .body_mut()
        .read_to_string()
        .with_context(|| format!("failed to read GitHub commit for {owner}/{repo}"))?;
    let sha = reply.trim();
    anyhow::ensure!(
        sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "GitHub gave {sha:?} as the newest commit of {owner}/{repo}"
    );
    Ok(sha.to_owned())
}

/// The files in a folder of a repository at a tag, by their path in the folder. For a small
/// folder of a big repository, whose archive would be a waste to download.
pub(crate) fn folder(
    owner: &str,
    repo: &str,
    tag: &str,
    path: &str,
) -> Result<Vec<(String, Vec<u8>)>> {
    let entries: Vec<FolderEntry> = agent()
        .get(format!(
            "https://api.github.com/repos/{owner}/{repo}/contents/{path}?ref={tag}"
        ))
        .call()
        .with_context(|| format!("failed to list {path} of {owner}/{repo} at {tag}"))?
        .body_mut()
        .read_json()
        .with_context(|| format!("failed to parse GitHub's list of {path} in {owner}/{repo}"))?;
    let mut files = Vec::new();
    for FolderEntry { name, download_url } in entries {
        if let Some(url) = download_url {
            let mut contents = Vec::new();
            io::Read::read_to_end(&mut open(&url)?, &mut contents)
                .with_context(|| format!("failed to download {url}"))?;
            files.push((name, contents));
        } else {
            let inner = folder(owner, repo, tag, &format!("{path}/{name}"))?;
            files.extend(
                inner
                    .into_iter()
                    .map(|(file, contents)| (format!("{name}/{file}"), contents)),
            );
        }
    }
    Ok(files)
}

impl GitHubRelease {
    pub(crate) fn asset_url(&self, name: &str) -> Result<&str> {
        self.assets
            .iter()
            .find(|asset| asset.name == name)
            .map(|asset| asset.browser_download_url.as_str())
            .with_context(|| format!("GitHub release missing asset '{name}'"))
    }
}

/// Download "url" to "dest". A url that names an existing local file is copied
/// instead of fetched — the network-free test hook shared by "tools" and "apps".
pub(crate) fn download_asset(url: &str, dest: &Path) -> Result<()> {
    let path = Path::new(url);
    if path.exists() {
        fs::copy(path, dest)?;
        return Ok(());
    }
    let mut reader = open(url)?;
    let mut out = fs::File::create(dest)?;
    io::copy(&mut reader, &mut out).with_context(|| format!("failed to download {url}"))?;
    Ok(())
}

fn open(url: &str) -> Result<ureq::BodyReader<'static>> {
    Ok(agent()
        .get(url)
        .call()
        .with_context(|| format!("failed to download {url}"))?
        .into_body()
        .into_reader())
}

pub(crate) fn sha256_file(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let read = io::Read::read(&mut file, &mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect())
}

/// Missing or blank expected digests are treated as unpinned.
pub(crate) fn verify_checksum(expected: Option<&str>, actual: &str, subject: &str) -> Result<()> {
    let Some(expected) = expected.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(());
    };
    if !actual.eq_ignore_ascii_case(expected) {
        anyhow::bail!(
            "checksum mismatch for {subject}: expected sha256 {expected}, downloaded {actual}"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_file_matches_known_digest() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("asset");
        std::fs::write(&path, b"hello").unwrap();
        assert_eq!(
            sha256_file(&path).unwrap(),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn verify_checksum_ignores_unpinned_values() {
        assert!(verify_checksum(None, "abc", "tool release v1").is_ok());
        assert!(verify_checksum(Some(""), "abc", "tool release v1").is_ok());
        assert!(verify_checksum(Some("   "), "abc", "tool release v1").is_ok());
    }

    #[test]
    fn verify_checksum_accepts_matching_digest_case_insensitively() {
        assert!(verify_checksum(Some("ABCDEF"), "abcdef", "tool release v1").is_ok());
    }

    #[test]
    fn verify_checksum_rejects_mismatched_digest() {
        let error = verify_checksum(Some("aabbcc"), "deadbeef", "tool release v1").unwrap_err();
        let message = error.to_string();
        assert!(message.contains("checksum mismatch for tool release v1"));
        assert!(message.contains("aabbcc"));
        assert!(message.contains("deadbeef"));
    }
}
