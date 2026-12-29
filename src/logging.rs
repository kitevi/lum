use std::{fs, path::Path};

use anyhow::{Context, Result};
use tracing_appender::{
    non_blocking::WorkerGuard,
    rolling::{RollingFileAppender, Rotation},
};
use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

pub fn init() -> Result<WorkerGuard> {
    let log_dir = crate::paths::log_dir()?;
    let (non_blocking, guard) = tracing_appender::non_blocking(appender(&log_dir)?);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(filter)
        .with(fmt::layer().with_writer(non_blocking).with_ansi(false))
        .init();

    tracing::info!(log_dir = %log_dir.display(), "logging initialized");
    Ok(guard)
}

/// A log file for each day, of which only the newest stay.
fn appender(dir: &Path) -> Result<RollingFileAppender> {
    fs::create_dir_all(dir)
        .with_context(|| format!("failed to create log directory {}", dir.display()))?;
    RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("lum.log")
        .max_log_files(7)
        .build(dir)
        .with_context(|| format!("failed to log to {}", dir.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_logs_are_deleted() {
        let dir = tempfile::tempdir().unwrap();
        for day in 10..30 {
            fs::write(dir.path().join(format!("lum.log.2026-01-{day}")), "").unwrap();
        }
        let _appender = appender(dir.path()).unwrap();
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 7);
    }
}
