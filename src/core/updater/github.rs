//! Zero-dependency GitHub Releases client and streaming downloader.
//!
//! Uses OS-native HTTPS tooling (`curl.exe` with PowerShell fallback on Windows;
//! `curl` on Linux) so AimRust requires zero extra Cargo crates.

use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;
use std::thread;
use std::time::Duration;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use super::json::{GitHubRelease, parse_github_release_json};
use super::{GITHUB_API_LATEST_URL, GITHUB_REPO, ReleaseInfo, WorkerEvent};

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Error categories returned by network / GitHub checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    Offline(String),
    NotFound,
    RateLimited,
    Failed(String),
}

fn user_agent() -> String {
    format!("AimRust/{}", env!("CARGO_PKG_VERSION"))
}

fn configure_hidden(cmd: &mut Command) {
    cmd.stdin(Stdio::null());
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
}

/// Validates that a download URL strictly targets HTTPS GitHub Releases for `GITHUB_REPO`.
pub fn validate_download_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    let expected_prefix = format!("https://github.com/{GITHUB_REPO}/releases/");
    let allowed = trimmed.starts_with(&expected_prefix)
        || trimmed.starts_with("https://objects.githubusercontent.com/");
    if !allowed {
        return Err(
            "Release download URL must point to HTTPS GitHub Releases for this repository.".into(),
        );
    }
    Ok(())
}

/// Validates an artifact filename against path traversal and unsupported extensions.
pub fn validate_artifact_filename(platform_key: &str, name: &str) -> Result<(), String> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains("..")
    {
        return Err("Release artifact filename is invalid.".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let valid_ext = if platform_key.starts_with("windows-") {
        lower.ends_with(".zip") || lower.ends_with(".exe")
    } else if platform_key.starts_with("linux-") {
        lower.ends_with(".appimage")
    } else {
        lower.ends_with(".zip") || lower.ends_with(".exe") || lower.ends_with(".appimage")
    };
    if !valid_ext {
        return Err(format!(
            "Unsupported artifact extension for platform {platform_key}: {trimmed}"
        ));
    }
    Ok(())
}

/// Fetches text content over HTTPS, returning HTTP status classification on failure.
pub fn fetch_text(url: &str, timeout_secs: u64) -> Result<String, FetchError> {
    if let Ok(text) = fetch_text_via_curl(url, timeout_secs) {
        return Ok(text);
    }
    #[cfg(windows)]
    {
        fetch_text_via_powershell(url, timeout_secs)
    }
    #[cfg(not(windows))]
    {
        fetch_text_via_curl(url, timeout_secs)
    }
}

fn fetch_text_via_curl(url: &str, timeout_secs: u64) -> Result<String, FetchError> {
    let curl_bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let mut cmd = Command::new(curl_bin);
    configure_hidden(&mut cmd);
    cmd.args([
        "-sS",
        "-L",
        "--connect-timeout",
        "12",
        "--max-time",
        &timeout_secs.to_string(),
        "-H",
        "Accept: application/vnd.github+json",
        "-H",
        "X-GitHub-Api-Version: 2022-11-28",
        "-A",
        &user_agent(),
        "-w",
        "\n__HTTP_CODE__:%{http_code}",
        url,
    ]);

    let output = cmd
        .output()
        .map_err(|e| FetchError::Offline(format!("HTTPS client unavailable: {e}")))?;
    if !output.status.success() {
        return Err(FetchError::Offline(
            "Unable to reach GitHub Releases (offline or network unreachable).".into(),
        ));
    }

    let full = String::from_utf8_lossy(&output.stdout);
    let Some((body, code_str)) = full.rsplit_once("\n__HTTP_CODE__:") else {
        return Err(FetchError::Failed("Unexpected HTTP response format.".into()));
    };
    let code: u16 = code_str.trim().parse().unwrap_or(0);
    classify_http_status(code)?;
    Ok(body.to_string())
}

#[cfg(windows)]
fn fetch_text_via_powershell(url: &str, timeout_secs: u64) -> Result<String, FetchError> {
    let script = format!(
        "$ErrorActionPreference='Stop'; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         $r = Invoke-WebRequest -Uri $env:AIMRUST_URL -TimeoutSec {timeout_secs} \
         -Headers @{{'User-Agent'=$env:AIMRUST_UA; 'Accept'='application/vnd.github+json'}} \
         -UseBasicParsing; \
         [Console]::Out.Write($r.Content)"
    );
    let mut cmd = Command::new("powershell.exe");
    configure_hidden(&mut cmd);
    cmd.args(["-NoProfile", "-Command", &script])
        .env("AIMRUST_URL", url)
        .env("AIMRUST_UA", user_agent());

    let output = cmd
        .output()
        .map_err(|e| FetchError::Offline(format!("PowerShell HTTPS fallback failed: {e}")))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        if stderr.contains("(404)") {
            return Err(FetchError::NotFound);
        }
        if stderr.contains("(403)") || stderr.contains("(429)") {
            return Err(FetchError::RateLimited);
        }
        return Err(FetchError::Offline(
            "Unable to reach GitHub Releases (offline or network unreachable).".into(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn classify_http_status(code: u16) -> Result<(), FetchError> {
    match code {
        200..=299 => Ok(()),
        404 => Err(FetchError::NotFound),
        403 | 429 => Err(FetchError::RateLimited),
        0 => Err(FetchError::Offline(
            "Unable to reach GitHub Releases (you appear to be offline).".into(),
        )),
        _ => Err(FetchError::Failed(format!(
            "GitHub Releases returned HTTP {code}."
        ))),
    }
}

/// Streams a remote HTTPS file directly to `dest_part`, sending periodic byte-progress updates.
pub fn download_file_with_progress(
    url: &str,
    dest_part: &Path,
    expected_bytes: u64,
    tx: &Sender<WorkerEvent>,
) -> Result<(), String> {
    validate_download_url(url)?;

    let curl_bin = if cfg!(windows) { "curl.exe" } else { "curl" };
    let mut cmd = Command::new(curl_bin);
    configure_hidden(&mut cmd);
    cmd.args([
        "-fsSL",
        "--connect-timeout",
        "15",
        "--max-time",
        "600",
        "-A",
        &user_agent(),
        "-o",
    ])
    .arg(dest_part)
    .arg(url)
    .stdout(Stdio::null())
    .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start download client ({curl_bin}): {e}"))?;

    loop {
        if let Ok(meta) = std::fs::metadata(dest_part) {
            let _ = tx.send(WorkerEvent::DownloadProgress {
                downloaded: meta.len(),
                total: expected_bytes,
            });
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    let final_len = std::fs::metadata(dest_part).map(|m| m.len()).unwrap_or(0);
                    if final_len == 0 {
                        return Err("Downloaded update file was empty.".into());
                    }
                    let _ = tx.send(WorkerEvent::DownloadProgress {
                        downloaded: final_len,
                        total: expected_bytes.max(final_len),
                    });
                    return Ok(());
                }
                return Err("Artifact download failed or was interrupted.".into());
            }
            Ok(None) => thread::sleep(Duration::from_millis(120)),
            Err(e) => return Err(format!("Failed monitoring download process: {e}")),
        }
    }
}

/// Fetches the latest GitHub release metadata for AimRust.
pub fn fetch_latest_release() -> Result<GitHubRelease, FetchError> {
    let raw = fetch_text(GITHUB_API_LATEST_URL, 20)?;
    parse_github_release_json(&raw).map_err(FetchError::Failed)
}

/// Selects the verified platform artifact and its companion `.sha256` asset from a release.
pub fn select_release_for_platform(
    release: &GitHubRelease,
    platform_key: &str,
) -> Result<ReleaseInfo, String> {
    let version = release
        .tag_name
        .trim()
        .trim_start_matches(['v', 'V'])
        .to_string();

    let artifact = release.assets.iter().find(|asset| {
        let lower = asset.name.to_ascii_lowercase();
        if lower.ends_with(".sha256") {
            return false;
        }
        if platform_key.starts_with("windows-") {
            (lower.contains("windows") || lower.contains("win64"))
                && (lower.ends_with(".zip") || lower.ends_with(".exe"))
        } else if platform_key.starts_with("linux-") {
            lower.ends_with(".appimage")
        } else {
            false
        }
    });

    let Some(asset) = artifact else {
        return Err(format!(
            "Version {version} was released, but no artifact for {platform_key} is published yet."
        ));
    };

    validate_artifact_filename(platform_key, &asset.name)?;
    validate_download_url(&asset.download_url)?;

    let expected_sha_name = format!("{}.sha256", asset.name);
    let sha_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case(&expected_sha_name))
        .ok_or_else(|| {
            format!(
                "Release checksum file ({expected_sha_name}) is missing. Unverified updates are rejected."
            )
        })?;
    validate_download_url(&sha_asset.download_url)?;

    Ok(ReleaseInfo {
        version,
        notes: release.body.clone(),
        artifact_filename: asset.name.clone(),
        download_url: asset.download_url.clone(),
        sha256_url: sha_asset.download_url.clone(),
        size_bytes: asset.size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_github_release_and_selects_platform_assets() {
        let json = r####"{
          "tag_name": "v0.1.5",
          "published_at": "2026-12-15T12:00:00Z",
          "body": "### What's New\n- Self-updater for Windows & Linux.",
          "draft": false,
          "assets": [
            {
              "name": "AimRust-0.1.5-x86_64.AppImage",
              "size": 42000000,
              "browser_download_url": "https://github.com/MichaelX17/AimRust/releases/download/v0.1.5/AimRust-0.1.5-x86_64.AppImage"
            },
            {
              "name": "AimRust-0.1.5-x86_64.AppImage.sha256",
              "size": 98,
              "browser_download_url": "https://github.com/MichaelX17/AimRust/releases/download/v0.1.5/AimRust-0.1.5-x86_64.AppImage.sha256"
            },
            {
              "name": "AimRust-0.1.5-windows-x86_64.zip",
              "size": 38000000,
              "browser_download_url": "https://github.com/MichaelX17/AimRust/releases/download/v0.1.5/AimRust-0.1.5-windows-x86_64.zip"
            },
            {
              "name": "AimRust-0.1.5-windows-x86_64.zip.sha256",
              "size": 100,
              "browser_download_url": "https://github.com/MichaelX17/AimRust/releases/download/v0.1.5/AimRust-0.1.5-windows-x86_64.zip.sha256"
            }
          ]
        }"####;

        let rel = parse_github_release_json(json).unwrap();
        assert_eq!(rel.tag_name, "v0.1.5");
        assert_eq!(rel.assets.len(), 4);

        let win = select_release_for_platform(&rel, "windows-x86_64").unwrap();
        assert_eq!(win.artifact_filename, "AimRust-0.1.5-windows-x86_64.zip");
        assert_eq!(win.size_bytes, 38_000_000);

        let linux = select_release_for_platform(&rel, "linux-x86_64").unwrap();
        assert_eq!(linux.artifact_filename, "AimRust-0.1.5-x86_64.AppImage");
    }

    #[test]
    fn rejects_untrusted_url_and_path_traversal() {
        assert!(validate_download_url("https://evil.example.com/AimRust.zip").is_err());
        assert!(validate_download_url("http://github.com/MichaelX17/AimRust/releases/download/v1/a.zip").is_err());
        assert!(validate_artifact_filename("linux-x86_64", "../escape.AppImage").is_err());
        assert!(validate_artifact_filename("windows-x86_64", "AimRust.sh").is_err());
    }
}
