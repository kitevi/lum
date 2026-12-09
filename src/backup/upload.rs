use anyhow::{Context, Result, bail};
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
//     https://4d2.sh
//       - same 0x0-style single-file host software as the retired x0.at
//       - worked
//       - NOTE: upload is https://4d2.sh but returned download URLs are on
//         https://dl.4d2.sh, hence the separate upload/download bases
//       - keeps the uploaded file name, so codes keep their ".tar.gz" suffix
//       - 1024 MiB max
//       - retention: 31–730 days, shorter for larger files
//
// Retired:
//
//     https://x0.at
//       - the 512 MiB / 3–100 day default until 2026-12-09
//       - TCP 443 stopped answering, so every upload died on "timeout: connect"
//
// Other candidates to keep in mind:
//
//     https://catbox.moe/user/api.php
//       curl -F 'reqtype=fileupload' -F 'fileToUpload=@file.tar.gz' https://catbox.moe/user/api.php
//       - worked, but 200 MB max, and it returns "https://files.catbox.moe/<id>.gz"
//         (drops the ".tar" part), so switching needs no restore change but
//         caps what the roms target can hold
//
//     https://curl-t.com
//       - answered 502 when checked, so unusable
//
//     https://litterbox.catbox.moe/resources/internals/api.php
//       - temporary only: 1h / 12h / 24h / 72h
//       curl -F 'reqtype=fileupload' -F 'time=24h' -F 'fileToUpload=@file.tar.gz' https://litterbox.catbox.moe/resources/internals/api.php
pub(crate) const BACKUP_UPLOAD_URL: &str = "https://4d2.sh";
pub(crate) const BACKUP_DOWNLOAD_URL: &str = "https://dl.4d2.sh";

pub(crate) fn upload_archive(archive: &Path) -> Result<String> {
    let file_name = archive
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("archive.tar.gz")
        .to_owned();
    let part = Part::file(archive)
        .with_context(|| format!("failed to open archive {}", archive.display()))?
        .file_name(&file_name);
    let response = crate::github::agent()
        .post(BACKUP_UPLOAD_URL)
        .send(Form::new().part("file", part))
        .with_context(|| format!("failed to upload to {BACKUP_UPLOAD_URL}"))?
        .body_mut()
        .read_to_string()
        .context("failed to read upload response")?;

    let url = clean_url(&response);
    if url.is_empty() {
        bail!("upload failed: empty response");
    }
    if !url.starts_with("http://") && !url.starts_with("https://") {
        bail!("upload failed: invalid URL response: {url}");
    }
    Ok(url)
}

pub(crate) fn restore_url(code: &str) -> String {
    format!("{BACKUP_DOWNLOAD_URL}/{code}")
}

pub(crate) fn code_from_url(url: &str) -> Result<String> {
    let path = url::Url::parse(url)
        .with_context(|| format!("failed to parse upload URL {url}"))?
        .path()
        .to_owned();
    // The code is whatever file name the host returned. Hosts may rename the
    // upload (catbox returns "archive.tar.gz" as "<id>.gz"), so restore must
    // reuse it verbatim instead of assuming a ".tar.gz" suffix.
    Path::new(&path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_owned)
        .ok_or_else(|| anyhow::anyhow!("upload failed: URL has no file name: {url}"))
}

fn clean_url(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_graphic() || *c == ' ')
        .collect::<String>()
        .trim()
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::{code_from_url, restore_url};

    // The code is the exact file name the host returned, so restore must
    // reconstruct the byte-identical URL regardless of how the host mangled
    // the uploaded file name (catbox truncates ".tar.gz" to ".gz").
    #[test]
    fn url_round_trips_through_code() {
        for url in [
            "https://dl.4d2.sh/GwNbyJYupbIQ.tar.gz", // 4d2.sh: keeps the suffix
            "https://dl.4d2.sh/jtPb.gz",             // host dropping the ".tar" part
            "https://dl.4d2.sh/Q9zc",                // host stripping the suffix entirely
        ] {
            let code = code_from_url(url).expect(url);
            assert_eq!(restore_url(&code), url);
        }
    }

    #[test]
    fn restore_urls_point_at_the_download_host() {
        assert_eq!(restore_url("Ab12.tar.gz"), "https://dl.4d2.sh/Ab12.tar.gz");
    }

    #[test]
    fn code_from_url_rejects_url_without_file_name() {
        assert!(code_from_url("https://dl.4d2.sh/").is_err());
    }
}
