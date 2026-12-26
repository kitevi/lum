//! Files of a GitHub repository, always at its newest commit.

use std::{
    env, fs,
    io::Read as _,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use flate2::read::GzDecoder;
use tempfile::NamedTempFile;

use super::part::Wanted;
use crate::github;

pub(crate) struct Repository {
    /// Owner and name.
    pub repo: &'static str,
    /// What to take and where it goes in the config folder: a folder with everything in it, or a
    /// single file.
    pub files: &'static [(&'static str, &'static str)],
}

impl Repository {
    pub fn fetch(&self) -> Result<Wanted> {
        let archive = NamedTempFile::new()?;
        github::download_asset(&self.url(), archive.path())?;
        self.unpack(archive.path())
            .with_context(|| format!("failed to unpack {}", self.repo))
    }

    /// GitHub's archive of the newest commit of the default branch. It counts against no limit,
    /// while GitHub's API, which could name the commit, answers 60 requests an hour. A test names a
    /// file instead, in `LUM_DOTFILES_TEST_ARCHIVE_<REPOSITORY>`.
    fn url(&self) -> String {
        let name = self.repo.rsplit('/').next().unwrap_or(self.repo);
        let variable = format!(
            "LUM_DOTFILES_TEST_ARCHIVE_{}",
            name.replace('-', "_").to_ascii_uppercase()
        );
        env::var(variable)
            .unwrap_or_else(|_| format!("https://github.com/{}/archive/HEAD.tar.gz", self.repo))
    }

    fn unpack(&self, archive: &Path) -> Result<Wanted> {
        let mut archive = tar::Archive::new(GzDecoder::new(fs::File::open(archive)?));
        let mut wanted = Wanted::default();
        for entry in archive.entries()? {
            let mut entry = entry?;
            // Links and folders carry nothing, and a link could lead out of the config folder.
            if !entry.header().entry_type().is_file() {
                continue;
            }
            let path = entry.path()?.into_owned();
            let targets = self.targets(&path);
            if targets.is_empty() {
                continue;
            }
            wanted.commit = short_commit(&path);
            let mut contents = Vec::new();
            entry.read_to_end(&mut contents)?;
            for target in targets {
                wanted.files.push((target, contents.clone()));
            }
        }
        for (from, to) in self.files {
            ensure!(
                wanted.files.iter().any(|(path, _)| path.starts_with(to)),
                "it has no {from}; upstream may have moved it"
            );
        }
        Ok(wanted)
    }

    /// Where a file of the archive goes in the config folder, by its path in the archive, which
    /// starts with a folder of the archive's own. A path that is not plain names goes nowhere.
    fn targets(&self, path: &Path) -> Vec<PathBuf> {
        if !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            return Vec::new();
        }
        let path: PathBuf = path.iter().skip(1).collect();
        self.files
            .iter()
            .filter_map(|(from, to)| {
                let inner = path.strip_prefix(from).ok()?;
                Some(Path::new(to).iter().chain(inner).collect())
            })
            .collect()
    }
}

/// The first seven characters of the commit, as Git shows it. The archive's own folder is named
/// for the repository and the commit: `uosc-e2955b217e39…`.
fn short_commit(path: &Path) -> Option<String> {
    let folder = path.iter().next()?.to_str()?;
    let (_, commit) = folder.rsplit_once('-')?;
    Some(commit.get(..7)?.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const REPOSITORY: Repository = Repository {
        repo: "someone/scripts",
        files: &[
            ("src/uosc", "scripts/uosc"),
            ("src/icons.otf", "fonts/icons.otf"),
            ("worker.lua", "scripts/worker-1.lua"),
            ("worker.lua", "scripts/worker-2.lua"),
        ],
    };

    fn targets(path: &str) -> Vec<PathBuf> {
        REPOSITORY.targets(Path::new(path))
    }

    #[test]
    fn a_folder_goes_with_all_that_is_in_it_and_a_file_as_often_as_it_is_named() {
        assert_eq!(
            targets("uosc-abc/src/uosc/lib/text.lua"),
            [Path::new("scripts/uosc/lib/text.lua")]
        );
        assert_eq!(
            targets("uosc-abc/src/icons.otf"),
            [Path::new("fonts/icons.otf")]
        );
        assert_eq!(
            targets("uosc-abc/worker.lua"),
            [
                Path::new("scripts/worker-1.lua"),
                Path::new("scripts/worker-2.lua")
            ]
        );
        for other in ["src/uosc.conf", "src/icons.otf.txt", "README.md", ""] {
            assert!(
                targets(&format!("uosc-abc/{other}")).is_empty(),
                "{other} is not taken"
            );
        }
    }

    #[test]
    fn a_path_that_could_lead_elsewhere_goes_nowhere() {
        for path in ["uosc-abc/src/uosc/../../../../x", "/uosc-abc/worker.lua"] {
            assert!(targets(path).is_empty(), "{path}");
        }
    }

    fn unpack(entries: &[(&str, tar::EntryType, &str)]) -> Result<Wanted> {
        let archive = NamedTempFile::new().unwrap();
        let encoder =
            flate2::write::GzEncoder::new(archive.as_file(), flate2::Compression::default());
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
        REPOSITORY.unpack(archive.path())
    }

    #[test]
    fn unpacking_takes_plain_files_and_misses_none() {
        use tar::EntryType::{Regular, Symlink};
        let mut entries = vec![
            ("my-scripts-0123456789/README.md", Regular, "readme"),
            ("my-scripts-0123456789/src/uosc/link", Symlink, ""),
            ("my-scripts-0123456789/src/uosc/main.lua", Regular, "main"),
            ("my-scripts-0123456789/worker.lua", Regular, "worker"),
        ];
        let error = unpack(&entries).err().unwrap().to_string();
        assert!(error.contains("no src/icons.otf"), "{error}");

        entries.push(("my-scripts-0123456789/src/icons.otf", Regular, "font"));
        let wanted = unpack(&entries).unwrap();
        let files = [
            ("scripts/uosc/main.lua", "main"),
            ("scripts/worker-1.lua", "worker"),
            ("scripts/worker-2.lua", "worker"),
            ("fonts/icons.otf", "font"),
        ]
        .map(|(path, text)| (path.into(), text.into()));
        assert_eq!(wanted.files, files);
        assert_eq!(wanted.commit.unwrap(), "0123456");
    }
}
