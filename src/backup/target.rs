use std::path::PathBuf;

pub(crate) const KEEP_BACKUPS: usize = 3;

pub(crate) const GLOBAL_EXCLUDE_GLOBS: &[&str] = &[
    "*.DS_Store",
    "._*",
    "Thumbs.db",
    "desktop.ini",
    "*.swp",
    "*.swo",
    "*~",
    ".Spotlight-V100",
    ".Trashes",
    ".fseventsd",
    ".TemporaryItems",
    ".git",
    ".svn",
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct BackupTarget {
    pub(crate) name: &'static str,
    pub(crate) path: &'static str,
    pub(crate) backup_prefix: &'static str,
}

/// ROMs, with the saves and save states mGBA keeps beside each ROM.
pub(crate) const ROMS: BackupTarget = BackupTarget {
    name: "roms",
    path: crate::paths::ROMS_FOLDER,
    backup_prefix: ".roms.backup-",
};

impl BackupTarget {
    pub(crate) fn target_path(self, home: &std::path::Path) -> PathBuf {
        home.join(self.path)
    }
}
