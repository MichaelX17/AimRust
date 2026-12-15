//! Pure-Rust strict SemVer comparison and artifact version extraction.

/// Parsed semantic version (`major.minor.patch` with optional pre-release tag).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

/// Outcome of comparing the running app version against a candidate release version.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VersionComparison {
    UpdateAvailable,
    UpToDate,
    DowngradeRejected,
}

impl SemVer {
    /// Parses a version string such as `"0.1.4"`, `"v0.2.0"`, or `"0.2.0-rc.1"`.
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim().trim_start_matches(['v', 'V']);
        if trimmed.is_empty() {
            return None;
        }
        // Strip build metadata (+...)
        let without_build = trimmed.split('+').next().unwrap_or(trimmed);
        let (core, pre) = match without_build.split_once('-') {
            Some((c, p)) if !p.is_empty() => (c, Some(p.to_string())),
            Some(_) => return None,
            None => (without_build, None),
        };
        let mut parts = core.split('.');
        let major = parts.next()?.parse::<u64>().ok()?;
        let minor = parts.next()?.parse::<u64>().ok()?;
        let patch = parts.next()?.parse::<u64>().ok()?;
        if parts.next().is_some() {
            return None;
        }
        Some(Self {
            major,
            minor,
            patch,
            pre,
        })
    }
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        let base = (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch));
        if base != std::cmp::Ordering::Equal {
            return base;
        }
        // SemVer 2.0: a release without pre-release has higher precedence than one with pre-release.
        match (&self.pre, &other.pre) {
            (None, None) => std::cmp::Ordering::Equal,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (Some(_), None) => std::cmp::Ordering::Less,
            (Some(a), Some(b)) => a.cmp(b),
        }
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Compares semantic versions strictly; never allows equal or older versions as updates.
pub fn compare_versions(current_raw: &str, candidate_raw: &str) -> Result<VersionComparison, String> {
    let current = SemVer::parse(current_raw)
        .ok_or_else(|| format!("Invalid current application version: {current_raw}"))?;
    let candidate = SemVer::parse(candidate_raw)
        .ok_or_else(|| format!("Invalid release version: {candidate_raw}"))?;

    match candidate.cmp(&current) {
        std::cmp::Ordering::Greater => Ok(VersionComparison::UpdateAvailable),
        std::cmp::Ordering::Equal => Ok(VersionComparison::UpToDate),
        std::cmp::Ordering::Less => Ok(VersionComparison::DowngradeRejected),
    }
}

/// Returns the platform key for the current build target (e.g. `windows-x86_64`, `linux-x86_64`).
pub fn current_platform_key() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// Normalizes an explicit version string or extracts a SemVer token from an artifact filename
/// (e.g. `"AimRust-0.1.5-x86_64.AppImage"` -> `Some("0.1.5")`).
pub fn resolve_target_version(
    artifact_filename: &str,
    explicit_version: Option<&str>,
) -> Option<String> {
    if let Some(version) = explicit_version {
        let trimmed = version.trim().trim_start_matches(['v', 'V']);
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    let bytes = artifact_filename.as_bytes();
    for i in 0..bytes.len() {
        if !bytes[i].is_ascii_digit() {
            continue;
        }
        let valid_boundary = if i == 0 {
            true
        } else {
            let prev = bytes[i - 1];
            if !prev.is_ascii_alphanumeric() {
                true
            } else if prev == b'v' || prev == b'V' {
                i == 1 || !bytes[i - 2].is_ascii_alphanumeric()
            } else {
                false
            }
        };
        if !valid_boundary {
            continue;
        }

        let mut idx = i;
        let mut dot_count = 0;
        let mut seg_len = 0;
        while idx < bytes.len() {
            let b = bytes[idx];
            if b.is_ascii_digit() {
                seg_len += 1;
                idx += 1;
            } else if b == b'.' && dot_count < 2 && seg_len > 0 {
                dot_count += 1;
                seg_len = 0;
                idx += 1;
            } else {
                break;
            }
        }
        if dot_count == 2 && seg_len > 0 {
            let end_boundary = idx == bytes.len() || matches!(bytes[idx], b'.' | b'-' | b'_');
            if end_boundary {
                return Some(artifact_filename[i..idx].to_string());
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_and_downgrade_rejection() {
        assert_eq!(compare_versions("0.1.4", "0.1.5").unwrap(), VersionComparison::UpdateAvailable);
        assert_eq!(compare_versions("0.1.4", "v0.2.0").unwrap(), VersionComparison::UpdateAvailable);
        assert_eq!(compare_versions("0.1.4", "0.1.4").unwrap(), VersionComparison::UpToDate);
        assert_eq!(compare_versions("0.2.0", "0.1.9").unwrap(), VersionComparison::DowngradeRejected);
        assert_eq!(compare_versions("0.2.0-rc.1", "0.2.0").unwrap(), VersionComparison::UpdateAvailable);
        assert!(compare_versions("0.1.4", "not-a-version").is_err());
    }

    #[test]
    fn extract_version_from_artifact_names() {
        assert_eq!(
            resolve_target_version("AimRust-0.1.5-x86_64.AppImage", None).as_deref(),
            Some("0.1.5")
        );
        assert_eq!(
            resolve_target_version("AimRust-v0.1.5-windows-x86_64.zip", Some("v0.1.5")).as_deref(),
            Some("0.1.5")
        );
        assert_eq!(resolve_target_version("AimRust.AppImage", None), None);
    }
}
