//! Fetching what lum installs: a repository at one commit, and the helper of a release.

use std::{
    fs,
    io::{self, Read},
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;

use super::catalog::{Helper, HelperBuild, Script};

/// The newest commit of the script's repository.
pub(crate) fn latest_commit(script: &Script) -> Result<String> {
    if let Some(archive) = test_file(script, "ARCHIVE") {
        // A fixture stands in for the repository, and its checksum for the commit, so a
        // changed fixture is a new commit.
        return Ok(crate::github::sha256_file(&archive)?[..40].to_owned());
    }
    crate::github::latest_commit(script.owner, script.repo)
}

/// The newest release of the script's repository, for its helper.
pub(crate) struct HelperRelease {
    pub version: String,
    url: String,
}

pub(crate) fn latest_helper(script: &Script, helper: &Helper) -> Result<HelperRelease> {
    if let Some(zip) = test_file(script, "HELPER") {
        let version = format!("test-{}", &crate::github::sha256_file(&zip)?[..7]);
        return Ok(HelperRelease {
            version,
            url: zip.display().to_string(),
        });
    }
    let release = crate::github::latest_release(script.owner, script.repo)?;
    let tag = release
        .tag_name
        .as_deref()
        .map(str::trim)
        .unwrap_or_default();
    if tag.is_empty() {
        bail!(
            "release metadata for {} is missing a version tag",
            script.name
        );
    }
    Ok(HelperRelease {
        version: tag.trim_start_matches('v').to_owned(),
        url: release.asset_url(helper.asset)?.to_owned(),
    })
}

/// Put what the script takes of its repository at `commit` under `tree`, laid out like
/// the config folder. Returns the files by their path in it. `work` holds the download.
pub(crate) fn fetch_repository(
    script: &Script,
    commit: &str,
    work: &Path,
    tree: &Path,
) -> Result<Vec<String>> {
    let url = match test_file(script, "ARCHIVE") {
        Some(path) => path.display().to_string(),
        None => format!(
            "https://github.com/{}/{}/archive/{commit}.tar.gz",
            script.owner, script.repo
        ),
    };
    let archive = work.join("repository.tar.gz");
    crate::github::download_asset(&url, &archive)?;
    unpack(script, &archive, tree)
}

/// Put the helper program of `release` under `tree`, executable. Returns its path in the
/// config folder.
pub(crate) fn fetch_helper(
    helper: &Helper,
    build: &HelperBuild,
    release: &HelperRelease,
    work: &Path,
    tree: &Path,
) -> Result<String> {
    let zip = work.join("helper.zip");
    crate::github::download_asset(&release.url, &zip)?;
    let mut archive = zip::ZipArchive::new(fs::File::open(&zip)?)
        .with_context(|| format!("{} is not a zip", helper.asset))?;
    let mut member = archive
        .by_name(build.file)
        .with_context(|| format!("{} has no {}", helper.asset, build.file))?;
    write_file(&tree.join(build.file), &mut member, true)?;
    Ok(build.file.to_owned())
}

fn test_file(script: &Script, kind: &str) -> Option<PathBuf> {
    std::env::var_os(script.test_env(kind)).map(PathBuf::from)
}

fn unpack(script: &Script, archive: &Path, tree: &Path) -> Result<Vec<String>> {
    let mut tar = tar::Archive::new(GzDecoder::new(fs::File::open(archive)?));
    let mut taken = vec![0usize; script.files.len()];
    let mut staged = Vec::new();
    for entry in tar
        .entries()
        .context("failed to read the repository archive")?
    {
        let mut entry = entry.context("failed to read the repository archive")?;
        // Links and folders carry nothing; a link could point out of the config folder.
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let Some(path) = repo_path(&entry.path()?) else {
            continue;
        };
        let targets = destinations(script.files, &path);
        if targets.is_empty() {
            continue;
        }
        let executable = entry.header().mode().is_ok_and(|mode| mode & 0o111 != 0);
        let mut data = Vec::new();
        entry
            .read_to_end(&mut data)
            .context("failed to read the repository archive")?;
        for (index, target) in targets {
            write_file(&tree.join(&target), &mut data.as_slice(), executable)?;
            taken[index] += 1;
            staged.push(target);
        }
    }
    if let Some(index) = taken.iter().position(|&count| count == 0) {
        bail!(
            "{}/{} has no {}; upstream may have moved it",
            script.owner,
            script.repo,
            script.files[index].0
        );
    }
    staged.sort();
    staged.dedup();
    Ok(staged)
}

/// A path inside the repository, from its path in the archive, which starts with the
/// archive's own folder. Anything that is not plain names is refused.
fn repo_path(path: &Path) -> Option<String> {
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_str()?),
            _ => return None,
        }
    }
    (parts.len() > 1).then(|| parts[1..].join("/"))
}

/// Where a file of the repository goes in the config folder, once for each of `files`
/// that takes it, with that one's index.
fn destinations(files: &[(&str, &str)], path: &str) -> Vec<(usize, String)> {
    files
        .iter()
        .enumerate()
        .filter_map(|(index, (from, to))| {
            let target = if from.ends_with('/') {
                format!("{to}{}", path.strip_prefix(from)?)
            } else if path == *from {
                (*to).to_owned()
            } else {
                return None;
            };
            Some((index, target))
        })
        .collect()
}

fn write_file(path: &Path, from: &mut impl Read, executable: bool) -> Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file =
        fs::File::create(path).with_context(|| format!("failed to write {}", path.display()))?;
    io::copy(from, &mut file).with_context(|| format!("failed to write {}", path.display()))?;
    #[cfg(unix)]
    if executable {
        use std::os::unix::fs::PermissionsExt as _;
        file.set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    #[cfg(not(unix))]
    let _ = executable;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILES: &[(&str, &str)] = &[
        ("src/uosc/", "scripts/uosc/"),
        ("src/fonts/icons.otf", "fonts/icons.otf"),
    ];

    #[test]
    fn a_folder_maps_with_its_contents_and_a_file_maps_alone() {
        assert_eq!(
            destinations(FILES, "src/uosc/lib/text.lua"),
            [(0, "scripts/uosc/lib/text.lua".to_owned())]
        );
        assert_eq!(
            destinations(FILES, "src/fonts/icons.otf"),
            [(1, "fonts/icons.otf".to_owned())]
        );
        assert!(destinations(FILES, "src/fonts/other.otf").is_empty());
        assert!(destinations(FILES, "src/uosc.conf").is_empty());
        assert!(destinations(FILES, "README.md").is_empty());
    }

    #[test]
    fn a_file_can_go_to_several_places() {
        let copies = [
            ("worker.lua", "scripts/worker-1.lua"),
            ("worker.lua", "scripts/worker-2.lua"),
        ];
        assert_eq!(
            destinations(&copies, "worker.lua"),
            [
                (0, "scripts/worker-1.lua".to_owned()),
                (1, "scripts/worker-2.lua".to_owned())
            ]
        );
    }

    #[test]
    fn archive_paths_lose_their_top_folder_and_refuse_escapes() {
        assert_eq!(
            repo_path(Path::new("uosc-abc/src/uosc/main.lua")).as_deref(),
            Some("src/uosc/main.lua")
        );
        assert_eq!(repo_path(Path::new("uosc-abc")), None);
        assert_eq!(repo_path(Path::new("uosc-abc/../../etc/passwd")), None);
        assert_eq!(repo_path(Path::new("/etc/passwd")), None);
    }

    fn archive(entries: &[(&str, tar::EntryType, &[u8], u32)]) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let encoder = flate2::write::GzEncoder::new(
            fs::File::create(dir.path().join("a.tar.gz")).unwrap(),
            flate2::Compression::default(),
        );
        let mut builder = tar::Builder::new(encoder);
        for (path, kind, data, mode) in entries {
            let mut header = tar::Header::new_gnu();
            header.set_entry_type(*kind);
            header.set_size(data.len() as u64);
            header.set_mode(*mode);
            if kind.is_symlink() {
                header.set_link_name("/etc/passwd").unwrap();
            }
            builder.append_data(&mut header, path, *data).unwrap();
        }
        builder.into_inner().unwrap().finish().unwrap();
        dir
    }

    const SCRIPT: Script = Script {
        name: "uosc",
        owner: "o",
        repo: "r",
        files: FILES,
        helper: None,
    };

    #[test]
    fn unpack_takes_only_mapped_regular_files() {
        use tar::EntryType::{Regular, Symlink};
        let source = archive(&[
            ("r-abc/src/uosc/main.lua", Regular, b"main", 0o644),
            ("r-abc/src/uosc/bin/tool", Regular, b"tool", 0o755),
            ("r-abc/src/uosc/link", Symlink, b"", 0o777),
            ("r-abc/src/fonts/icons.otf", Regular, b"font", 0o644),
            ("r-abc/README.md", Regular, b"readme", 0o644),
        ]);
        let tree = tempfile::tempdir().unwrap();
        let files = unpack(&SCRIPT, &source.path().join("a.tar.gz"), tree.path()).unwrap();
        assert_eq!(
            files,
            [
                "fonts/icons.otf",
                "scripts/uosc/bin/tool",
                "scripts/uosc/main.lua"
            ]
        );
        assert_eq!(
            fs::read(tree.path().join("scripts/uosc/main.lua")).unwrap(),
            b"main"
        );
        assert!(!tree.path().join("scripts/uosc/link").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt as _;
            let mode = |path: &str| {
                fs::metadata(tree.path().join(path))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o111
            };
            assert_ne!(mode("scripts/uosc/bin/tool"), 0);
            assert_eq!(mode("scripts/uosc/main.lua"), 0);
        }
    }

    #[test]
    fn unpack_fails_when_upstream_moved_something_the_script_takes() {
        let source = archive(&[(
            "r-abc/src/uosc/main.lua",
            tar::EntryType::Regular,
            b"x",
            0o644,
        )]);
        let tree = tempfile::tempdir().unwrap();
        let error = unpack(&SCRIPT, &source.path().join("a.tar.gz"), tree.path()).unwrap_err();
        assert!(error.to_string().contains("src/fonts/icons.otf"), "{error}");
    }
}
