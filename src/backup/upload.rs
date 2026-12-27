use anyhow::{Context, Result, bail};
use serde::Deserialize;
use std::path::Path;
use ureq::unversioned::multipart::{Form, Part};

// Public file host used by `lum backup`. This must work with the current
// upload/restore flow:
//  1. upload via multipart form field: file=@archive.tar.gz
//  2. return a direct URL to the uploaded file
//  3. allow restore by reconstructing: <download-base>/<code>
//
// Current host (verified 2026-12-09):
//
//     https://isrv.nl
//       - upload: POST multipart to https://isrv.nl/ with fields
//         file=@archive.tar.gz and expires=<hours>; the JSON reply's
//         `filename` is the direct download URL
//         (https://isrv.nl/d/<id>/<name>), hence the separate bases
//       - download: GET that URL serves the bytes directly
//       - 1024 MiB max
//       - retention: `expires` hours, capped by a size-based policy
//         (8760 requested on a 2.3 MB file yielded ~363 days)
//
// Retired:
//
//     https://4d2.sh
//       - the 1024 MiB / 31–730 day host until 2026-12-09
//       - uploads completed, but downloads from dl.4d2.sh trickled at
//         ~10 KB/s (measured): the verify re-download after every create
//         took minutes, and a roms restore would have taken hours
//
//     https://x0.at
//       - the 512 MiB / 3–100 day default until 2026-12-09
//       - TCP 443 stopped answering, so every upload died on "timeout: connect"
//
// Other candidates measured 2026-12-09 and rejected:
//
//     https://catbox.moe/user/api.php (200 MB, permanent)
//       - download throttled to ~6–18 KB/s, the same trickle as 4d2.sh
//     https://temp.sh/upload (4 GB)
//       - fast both ways, but files expire after 3 days and downloading
//         needs a POST to the file URL (GET returns an HTML page)
//     https://filebin.net/{bin}/{filename} (binary POST, S3-backed downloads)
//       - fast downloads, but bins expire 7 days after creation
//     https://0x0.st
//       - uploads disabled by the operator; litterbox.catbox.moe throttles
//         and resets connections like catbox
pub(crate) const BACKUP_UPLOAD_URL: &str = "https://isrv.nl/";
pub(crate) const BACKUP_DOWNLOAD_URL: &str = "https://isrv.nl/d";

/// Retention requested at upload, in hours. iSRV caps this by file size.
const EXPIRES_HOURS: &str = "8760";

#[derive(Deserialize)]
struct UploadResponse {
    status: String,
    // The direct download URL, e.g. https://isrv.nl/d/<id>/<name>.
    filename: String,
}

pub(crate) fn upload_archive(archive: &Path) -> Result<String> {
    let file_name = archive
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("archive.tar.gz")
        .to_owned();
    let part = Part::file(archive)
        .with_context(|| format!("failed to open archive {}", archive.display()))?
        .file_name(&file_name);
    let response: UploadResponse = crate::github::agent()
        .post(BACKUP_UPLOAD_URL)
        .send(
            Form::new()
                .part("file", part)
                .text("expires", EXPIRES_HOURS),
        )
        .with_context(|| format!("failed to upload to {BACKUP_UPLOAD_URL}"))?
        .body_mut()
        .read_json()
        .context("failed to parse upload response")?;

    if response.status != "success" {
        bail!("upload failed: unexpected status {:?}", response.status);
    }
    let url = response.filename;
    if !url.starts_with("http://") && !url.starts_with("https://") {
        bail!("upload failed: invalid URL response: {url}");
    }
    Ok(url)
}

pub(crate) fn restore_url(code: &str) -> String {
    format!("{BACKUP_DOWNLOAD_URL}/{code}")
}

pub(crate) fn code_from_url(url: &str) -> Result<String> {
    let parsed =
        url::Url::parse(url).with_context(|| format!("failed to parse upload URL {url}"))?;
    let segments: Vec<&str> = parsed
        .path_segments()
        .map(|segments| segments.collect())
        .unwrap_or_default();
    // The code is whatever follows the download base's last segment ("d" in
    // https://isrv.nl/d/<id>/<name>), so restore can rebuild the download
    // URL verbatim. A URL without that shape falls back to its file name.
    let code = match segments.iter().position(|segment| *segment == "d") {
        Some(index) => segments[index + 1..].join("/"),
        None => segments.last().copied().unwrap_or_default().to_owned(),
    };
    if code.is_empty() {
        bail!("upload failed: URL has no file name: {url}");
    }
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::{code_from_url, restore_url};

    // The code is everything after the download base ("/d/"), so restore
    // must reconstruct the byte-identical URL from "<id>/<file name>".
    #[test]
    fn url_round_trips_through_code() {
        for url in [
            "https://isrv.nl/d/qa6ghZ5y/roms-backup-Ab12.tar.gz",
            "https://isrv.nl/d/qa6ghZ5y", // short-URL form: id only
        ] {
            let code = code_from_url(url).expect(url);
            assert_eq!(restore_url(&code), url);
        }
    }

    #[test]
    fn restore_urls_point_at_the_download_host() {
        assert_eq!(
            restore_url("qa6ghZ5y/roms-backup-Ab12.tar.gz"),
            "https://isrv.nl/d/qa6ghZ5y/roms-backup-Ab12.tar.gz"
        );
    }

    #[test]
    fn code_from_url_rejects_url_without_file_name() {
        assert!(code_from_url("https://isrv.nl/d/").is_err());
        assert!(code_from_url("https://isrv.nl/").is_err());
    }
}
