use std::{fs, io, path::Path, time::Duration};

use anyhow::{Context, Result};

/// Shared HTTP agent: connection and read-stall timeouts, no cap on total
/// transfer time so large archives can finish on slow links.
pub(crate) fn agent() -> ureq::Agent {
    agent_with_timeouts(Duration::from_secs(30), Duration::from_secs(60))
}

/// An agent for small update checks, which must not stall a command for a minute offline.
pub(crate) fn agent_with_timeouts(connect: Duration, per_read: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .user_agent(format!("lum/{}", env!("CARGO_PKG_VERSION")))
        .timeout_connect(Some(connect))
        .timeout_per_read(Some(per_read))
        .build()
        .into()
}

/// Download "url" to "dest". A url that names an existing local file is copied
/// instead of fetched — the network-free test hook shared by lum's downloads.
pub(crate) fn download_asset(url: &str, dest: &Path) -> Result<()> {
    download_with(&agent(), url, dest)
}

/// Like download_asset, with short timeouts for small update checks.
pub(crate) fn download_asset_short(url: &str, dest: &Path) -> Result<()> {
    let agent = agent_with_timeouts(Duration::from_secs(5), Duration::from_secs(15));
    download_with(&agent, url, dest)
}

fn download_with(agent: &ureq::Agent, url: &str, dest: &Path) -> Result<()> {
    let path = Path::new(url);
    if path.exists() {
        fs::copy(path, dest)?;
        return Ok(());
    }
    let mut reader = agent
        .get(url)
        .call()
        .with_context(|| format!("failed to download {url}"))?
        .into_body()
        .into_reader();
    let mut out = fs::File::create(dest)?;
    io::copy(&mut reader, &mut out).with_context(|| format!("failed to download {url}"))?;
    Ok(())
}
