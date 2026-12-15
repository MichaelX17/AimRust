//! Pre-update config/scores safety backups, atomic staging, and managed launch guards.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::paths;

use super::{GITHUB_RELEASES_URL, linux, windows};

/// Returns the root directory for AimRust update staging and safety backups:
/// `<base_config_dir>/updates/` (works in both portable and standard install modes).
pub fn updates_root_dir() -> Result<PathBuf, String> {
    let base = paths::base_config_dir()
        .ok_or_else(|| "Unable to resolve AimRust configuration directory.".to_string())?;
    let dir = base.join("updates");
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create updates directory: {e}"))?;
    Ok(dir)
}

/// Safely joins a single child segment under `parent`, rejecting traversal or absolute paths.
pub fn safe_join_child(parent: &Path, child: &str) -> Result<PathBuf, String> {
    let child_path = Path::new(child);
    let mut comps = child_path.components();
    match (comps.next(), comps.next()) {
        (Some(Component::Normal(seg)), None) => Ok(parent.join(seg)),
        _ => Err(format!("Unsafe relative path segment: {child}")),
    }
}

/// Creates a pre-update safety backup of `settings.toml` and `scores.toml` inside
/// `<updates_root>/backups/pre-v<version>-<epoch>/`.
pub fn create_safety_backup(updates_root: &Path, target_version: &str) -> Result<PathBuf, String> {
    let backups_root = safe_join_child(updates_root, "backups")?;
    let epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let clean_ver = target_version.trim().trim_start_matches(['v', 'V']);
    let folder_name = format!("pre-v{clean_ver}-{epoch}");
    let backup_dir = safe_join_child(&backups_root, &folder_name)?;
    fs::create_dir_all(&backup_dir)
        .map_err(|e| format!("Failed to create pre-update backup directory: {e}"))?;

    if let Some(config_dir) = paths::base_config_dir() {
        for filename in ["settings.toml", "scores.toml"] {
            let src = config_dir.join(filename);
            if src.is_file() {
                let dst = backup_dir.join(filename);
                fs::copy(&src, &dst)
                    .map_err(|e| format!("Failed to back up {filename} before update: {e}"))?;
            }
        }
    }

    Ok(backup_dir)
}

/// Returns `(script_filename, script_body)` for the requested `platform_key`.
pub fn build_apply_script_for_platform(
    platform_key: &str,
    artifact_filename: &str,
    target_version: Option<&str>,
) -> (&'static str, String) {
    if platform_key.starts_with("windows-") {
        (
            windows::APPLY_SCRIPT_FILENAME,
            windows::build_apply_script_with_version(artifact_filename, target_version),
        )
    } else {
        (
            linux::APPLY_SCRIPT_FILENAME,
            linux::build_apply_script_with_version(artifact_filename, target_version),
        )
    }
}

/// Promotes a verified `.part` file into `<updates_root>/staged/v<version>/<artifact_filename>`,
/// writes the OS-specific apply/rollback script, and applies executable permissions on Linux.
pub fn finalize_staged_artifact(
    updates_root: &Path,
    platform_key: &str,
    version: &str,
    artifact_filename: &str,
    part_path: &Path,
) -> Result<(PathBuf, PathBuf), String> {
    let clean_ver = version.trim().trim_start_matches(['v', 'V']);
    let staged_root = safe_join_child(updates_root, "staged")?;
    let version_dir = safe_join_child(&staged_root, &format!("v{clean_ver}"))?;
    fs::create_dir_all(&version_dir)
        .map_err(|e| format!("Failed to create staged version directory: {e}"))?;

    let final_artifact = safe_join_child(&version_dir, artifact_filename)?;
    if final_artifact.exists() {
        let _ = fs::remove_file(&final_artifact);
    }
    fs::rename(part_path, &final_artifact)
        .map_err(|e| format!("Failed to finalize staged update artifact: {e}"))?;

    let (script_name, script_body) =
        build_apply_script_for_platform(platform_key, artifact_filename, Some(clean_ver));
    let script_path = safe_join_child(&version_dir, script_name)?;
    fs::write(&script_path, script_body)
        .map_err(|e| format!("Failed to write update apply script: {e}"))?;

    if !platform_key.starts_with("windows-") {
        linux::mark_staged_files_executable(&script_path, &final_artifact);
    }

    Ok((final_artifact, script_path))
}

/// Validates that `apply_script_path` resides inside the managed `<updates_root>/staged/` tree
/// and launches the OS-specific update helper script.
pub fn launch_verified_staged_update(apply_script_path: &Path) -> Result<(), String> {
    let updates_root = updates_root_dir()?;
    let staged_root = safe_join_child(&updates_root, "staged")?;
    let canon_staged = fs::canonicalize(&staged_root)
        .map_err(|_| "Staged updates directory was not found.".to_string())?;
    let canon_script = fs::canonicalize(apply_script_path)
        .map_err(|_| "Staged update helper script was not found.".to_string())?;

    if !canon_script.starts_with(&canon_staged) || !canon_script.is_file() {
        return Err(
            "Update helper script must reside inside the managed staged updates directory.".into(),
        );
    }

    #[cfg(target_os = "windows")]
    {
        windows::launch_staged_update(&canon_script)
    }
    #[cfg(target_os = "linux")]
    {
        linux::launch_staged_update(&canon_script)
    }
    #[cfg(not(any(target_os = "windows", target_os = "linux")))]
    {
        let _ = canon_script;
        Err("Automatic in-place update is supported on Windows and Linux.".into())
    }
}

/// Opens the AimRust GitHub Releases page in the user's default browser.
pub fn open_releases_page() {
    #[cfg(target_os = "windows")]
    {
        let _ = Command::new("explorer.exe")
            .arg(GITHUB_RELEASES_URL)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    #[cfg(target_os = "linux")]
    {
        let _ = Command::new("xdg-open")
            .arg(GITHUB_RELEASES_URL)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
}
