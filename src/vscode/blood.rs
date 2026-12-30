use std::{
    collections::BTreeMap,
    env, fs,
    io::Read as _,
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};
use flate2::read::GzDecoder;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tempfile::NamedTempFile;

use super::{NO_CODE, RELOAD, find_code, give, installed_version, take};
use crate::{
    github,
    items::{INSTALL, Intent, Item, NOT_INSTALLED, Plan, Run, State, UNINSTALL, UPDATE},
    paths,
};

const ID: &str = "anomalyco.blood";
const BUNDLED_TAG: &str = "v0.0.26";
const CHECK_INTERVAL_SECS: u64 = 6 * 60 * 60;
const RETRY_BACKOFF_SECS: u64 = 15 * 60;
const LATEST_RELEASE_URL: &str = "https://api.github.com/repos/anomalyco/blood/releases/latest";
const ICON_SVG: &str = include_str!("blood/icon.svg");

/// The files editors/textmate/ ships and this extension packages.
const UPSTREAM_FILES: [&str; 5] = [
    "package.json",
    "blood.tmLanguage.json",
    "language-configuration.json",
    "README.md",
    "LICENSE",
];

/// The files that make two versions differ; a README edit alone is no new version.
const HASHED_FILES: [&str; 4] = [
    "package.json",
    "blood.tmLanguage.json",
    "language-configuration.json",
    "icon.svg",
];

/// Local release JSON or tag archive in place of GitHub, for tests.
const TEST_RELEASE: &str = "LUM_VSCODE_TEST_BLOOD_RELEASE";
const TEST_ARCHIVE: &str = "LUM_VSCODE_TEST_BLOOD_ARCHIVE";

pub(crate) static BLOOD: BloodExtension = BloodExtension;

pub(crate) struct BloodExtension;

/// The target extension lum has checked, kept in lum's state folder so state, status and
/// install/update all compare against and install the very same files.
#[derive(Clone, Serialize, Deserialize)]
struct Cached {
    tag: String,
    version: String,
    files: BTreeMap<String, String>,
    /// Unix seconds of the last successful upstream check; 0 for the bundled seed.
    checked_at: u64,
    /// Unix seconds before which a failed refresh is not retried.
    retry_after: u64,
    #[serde(default)]
    published_at: Option<String>,
}

impl Cached {
    fn usable(&self) -> bool {
        self.version.starts_with("0.0.0+blood.sha")
            && UPSTREAM_FILES
                .iter()
                .all(|name| self.files.contains_key(*name))
            && self.files.contains_key("icon.svg")
    }
}

struct Target {
    cached: Cached,
    note: Option<String>,
}

impl Target {
    fn from_cached(cached: Cached, note: Option<String>) -> Self {
        Self { cached, note }
    }
}

#[derive(Deserialize)]
struct ReleaseInfo {
    tag_name: String,
    #[serde(default)]
    published_at: Option<String>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn cache_file() -> Result<PathBuf> {
    paths::state_dir("vscode-blood.json")
}

fn read_cache() -> Option<Cached> {
    let text = fs::read_to_string(cache_file().ok()?).ok()?;
    let cached: Cached = serde_json::from_str(&text).ok()?;
    cached.usable().then_some(cached)
}

/// Best effort: a cache that cannot be saved must never stop state or an install.
fn save_cache(cached: &Cached) {
    let save = || -> Result<()> {
        let path = cache_file()?;
        let dir = path.parent().context("cache file has no folder")?;
        fs::create_dir_all(dir)?;
        let mut tmp = NamedTempFile::new_in(dir)?;
        let bytes = serde_json::to_vec_pretty(cached)?;
        std::io::Write::write_all(&mut tmp, &bytes)?;
        tmp.persist(&path)?;
        Ok(())
    };
    if let Err(error) = save() {
        tracing::warn!(?error, "could not save blood grammar cache");
    }
}

fn target() -> Target {
    let now = now();
    let cached = read_cache();
    if let Some(cached) = &cached {
        let fresh =
            cached.checked_at != 0 && now.saturating_sub(cached.checked_at) < CHECK_INTERVAL_SECS;
        if now < cached.retry_after || fresh {
            return Target::from_cached(cached.clone(), cache_note(cached));
        }
    }
    match fetch_upstream() {
        Ok(fresh) => {
            save_cache(&fresh);
            Target::from_cached(fresh, None)
        }
        Err(error) => {
            tracing::warn!(?error, "blood grammar update check failed");
            let mut next = cached.unwrap_or_else(bundled_cached);
            next.retry_after = now + RETRY_BACKOFF_SECS;
            save_cache(&next);
            let note = Some(if next.checked_at == 0 {
                format!("bundled grammar from {BUNDLED_TAG}; upstream check failed")
            } else {
                "last upstream check failed; using cached grammar".to_owned()
            });
            Target::from_cached(next, note)
        }
    }
}

fn cache_note(cached: &Cached) -> Option<String> {
    if cached.checked_at == 0 {
        Some(format!("bundled grammar from {BUNDLED_TAG}"))
    } else if cached.retry_after != 0 {
        Some("last upstream check failed; using cached grammar".to_owned())
    } else {
        None
    }
}

fn bundled_cached() -> Cached {
    let raw = BTreeMap::from([
        (
            "package.json".to_owned(),
            include_str!("blood/package.json").to_owned(),
        ),
        (
            "blood.tmLanguage.json".to_owned(),
            include_str!("blood/blood.tmLanguage.json").to_owned(),
        ),
        (
            "language-configuration.json".to_owned(),
            include_str!("blood/language-configuration.json").to_owned(),
        ),
        (
            "README.md".to_owned(),
            include_str!("blood/README.md").to_owned(),
        ),
        (
            "LICENSE".to_owned(),
            include_str!("blood/LICENSE").to_owned(),
        ),
    ]);
    let (files, version) = build_files(raw).expect("bundled blood files are valid");
    Cached {
        tag: BUNDLED_TAG.to_owned(),
        version,
        files,
        checked_at: 0,
        retry_after: 0,
        published_at: None,
    }
}

fn fetch_upstream() -> Result<Cached> {
    let release_url = env::var(TEST_RELEASE).unwrap_or_else(|_| LATEST_RELEASE_URL.to_owned());
    let release_file = NamedTempFile::new()?;
    github::download_asset_short(&release_url, release_file.path())?;
    let release: ReleaseInfo = serde_json::from_reader(fs::File::open(release_file.path())?)?;
    ensure!(
        !release.tag_name.is_empty()
            && release
                .tag_name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_')),
        "unexpected blood release tag {:?}",
        release.tag_name
    );
    let archive_url = env::var(TEST_ARCHIVE).unwrap_or_else(|_| {
        format!(
            "https://github.com/anomalyco/blood/archive/refs/tags/{}.tar.gz",
            release.tag_name
        )
    });
    let archive = NamedTempFile::new()?;
    github::download_asset_short(&archive_url, archive.path())?;
    let (files, version) = build_files(unpack(archive.path())?)?;
    Ok(Cached {
        tag: release.tag_name,
        version,
        files,
        checked_at: now(),
        retry_after: 0,
        published_at: release.published_at,
    })
}

/// Pins the manifest to 0.0.0 with lum's icon, checks the JSON files, and hashes the
/// functional files.
fn build_files(mut files: BTreeMap<String, String>) -> Result<(BTreeMap<String, String>, String)> {
    let mut manifest: serde_json::Value =
        serde_json::from_str(files.get("package.json").context("missing package.json")?)?;
    ensure!(manifest.is_object(), "package.json is not an object");
    manifest["version"] = "0.0.0".into();
    manifest["icon"] = "icon.svg".into();
    for json_file in ["blood.tmLanguage.json", "language-configuration.json"] {
        serde_json::from_str::<serde_json::Value>(
            files
                .get(json_file)
                .with_context(|| format!("missing {json_file}"))?,
        )
        .with_context(|| format!("{json_file} is not valid JSON"))?;
    }
    for required in UPSTREAM_FILES {
        ensure!(files.contains_key(required), "archive has no {required}");
    }
    files.insert(
        "package.json".to_owned(),
        serde_json::to_string_pretty(&manifest)?,
    );
    files.insert("icon.svg".to_owned(), ICON_SVG.to_owned());

    let mut hash = Sha256::new();
    for name in HASHED_FILES {
        hash.update(files[name].as_bytes());
    }
    let hex: String = hash.finalize()[..4]
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    Ok((files, format!("0.0.0+blood.sha{hex}")))
}

fn unpack(archive: &Path) -> Result<BTreeMap<String, String>> {
    let mut archive = tar::Archive::new(GzDecoder::new(fs::File::open(archive)?));
    let mut files = BTreeMap::new();
    for entry in archive.entries()? {
        let mut entry = entry?;
        // Links and folders carry nothing, and a link could point outside the archive.
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path = entry.path()?.into_owned();
        if !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            continue;
        }
        let stripped: PathBuf = path.components().skip(1).collect();
        let Ok(rel) = stripped.strip_prefix("editors/textmate") else {
            continue;
        };
        if rel.components().count() != 1 {
            continue;
        }
        let Some(name) = rel.to_str().filter(|name| UPSTREAM_FILES.contains(name)) else {
            continue;
        };
        let mut text = String::new();
        entry.read_to_string(&mut text)?;
        files.insert(name.to_owned(), text);
    }
    for name in UPSTREAM_FILES {
        ensure!(
            files.contains_key(name),
            "archive has no editors/textmate/{name}"
        );
    }
    Ok(files)
}

fn packaged(files: &BTreeMap<String, String>, version: &str) -> Result<Vec<(String, String)>> {
    files
        .iter()
        .map(|(path, text)| {
            if path == "package.json" {
                let mut manifest: serde_json::Value = serde_json::from_str(text)?;
                manifest["version"] = version.into();
                Ok((path.clone(), serde_json::to_string_pretty(&manifest)?))
            } else {
                Ok((path.clone(), text.clone()))
            }
        })
        .collect()
}

impl Item for BloodExtension {
    fn name(&self) -> &'static str {
        "blood"
    }

    fn category(&self) -> &'static str {
        "extension"
    }

    fn description(&self) -> &'static str {
        "VS Code extension: Blood syntax highlighting"
    }

    fn state(&self) -> Result<State> {
        let Some(code) = find_code() else {
            return Ok(State::Unavailable(NO_CODE.into()));
        };
        let Some(installed) = installed_version(&code, ID)? else {
            return Ok(State::NotInstalled);
        };
        Ok(if installed == target().cached.version {
            State::Installed
        } else {
            State::Outdated
        })
    }

    fn version(&self) -> Result<Option<String>> {
        let Some(code) = find_code() else {
            return Ok(None);
        };
        installed_version(&code, ID)
    }

    fn status_details(&self) -> Result<Vec<String>> {
        let target = target();
        let mut value = format!("blood {}", target.cached.tag);
        if let Some(published) = &target.cached.published_at {
            let day = published.get(..10).unwrap_or(published);
            value.push_str(&format!(" (released {day})"));
        }
        if let Some(note) = target.note {
            value.push_str(&format!(" ({note})"));
        }
        Ok(vec![format!("{:<18} {value}", "Upstream:")])
    }

    fn plan(&'static self, _intent: Intent, force: bool) -> Result<Plan> {
        let code = find_code().context(NO_CODE)?;
        let installed = installed_version(&code, ID)?;
        let target = target().cached;
        let mut plan = Plan::new();
        if !force && installed.as_deref() == Some(target.version.as_str()) {
            return Ok(plan);
        }
        let files = packaged(&target.files, &target.version)?;
        let act = move |_: &mut Run| give(&code, files);
        if installed.is_some() {
            plan.step_follow_up(UPDATE, "", RELOAD, act);
        } else {
            plan.step(INSTALL, "", act);
        }
        Ok(plan)
    }

    fn uninstall(&self, run: &mut Run) -> Result<()> {
        let code = find_code().context(NO_CODE)?;
        ensure!(installed_version(&code, ID)?.is_some(), NOT_INSTALLED);
        run.step(UNINSTALL, "", || take(&code, ID))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unpack_entries(
        entries: &[(&str, tar::EntryType, &str)],
    ) -> Result<BTreeMap<String, String>> {
        let archive = NamedTempFile::new().unwrap();
        let encoder = flate2::write::GzEncoder::new(
            archive.reopen().unwrap(),
            flate2::Compression::default(),
        );
        let mut builder = tar::Builder::new(encoder);
        for (path, kind, text) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(*kind);
            header.set_size(text.len() as u64);
            header.set_mode(0o644);
            if kind.is_symlink() {
                header.set_link_name("/etc/passwd").unwrap();
            }
            builder
                .append_data(&mut header, path, text.as_bytes())
                .unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap();
        unpack(archive.path())
    }

    fn upstream_entries() -> Vec<(&'static str, tar::EntryType, &'static str)> {
        use tar::EntryType::{Regular, Symlink};
        vec![
            (
                "blood-0.0.28/editors/textmate/package.json",
                Regular,
                r#"{"version":"0.1.0"}"#,
            ),
            (
                "blood-0.0.28/editors/textmate/blood.tmLanguage.json",
                Regular,
                "{}",
            ),
            (
                "blood-0.0.28/editors/textmate/language-configuration.json",
                Regular,
                "{}",
            ),
            ("blood-0.0.28/editors/textmate/README.md", Regular, "readme"),
            ("blood-0.0.28/editors/textmate/LICENSE", Regular, "license"),
            ("blood-0.0.28/editors/textmate/link", Symlink, ""),
            (
                "blood-0.0.28/editors/zed/extension.toml",
                Regular,
                "other editor",
            ),
            (
                "blood-0.0.28/editors/textmate/sub/extra.json",
                Regular,
                "nested",
            ),
        ]
    }

    #[test]
    fn unpack_takes_only_plain_textmate_files() {
        let files = unpack_entries(&upstream_entries()).unwrap();
        assert_eq!(files.len(), UPSTREAM_FILES.len());
        assert_eq!(files["README.md"], "readme");

        let mut missing = upstream_entries();
        missing.retain(|(path, _, _)| !path.ends_with("language-configuration.json"));
        let error = unpack_entries(&missing).err().unwrap().to_string();
        assert!(
            error.contains("editors/textmate/language-configuration.json"),
            "{error}"
        );
    }

    #[test]
    fn version_hashes_functional_files_and_not_readme_or_tag() {
        let files = unpack_entries(&upstream_entries()).unwrap();
        let (_, base) = build_files(files.clone()).unwrap();
        let mut readme_only = files.clone();
        readme_only.insert("README.md".to_owned(), "another readme".to_owned());
        let (_, readme_version) = build_files(readme_only).unwrap();
        assert_eq!(base, readme_version);

        let mut grammar = files;
        grammar.insert(
            "blood.tmLanguage.json".to_owned(),
            r#"{"scopeName":"source.blood"}"#.to_owned(),
        );
        let (packaged_files, changed) = build_files(grammar).unwrap();
        assert_ne!(base, changed);
        assert!(changed.starts_with("0.0.0+blood.sha"));
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&packaged_files["package.json"]).unwrap()["icon"],
            "icon.svg"
        );
    }
}
