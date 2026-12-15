//! Windows portable self-update apply/rollback script generator & launcher.
//!
//! Improvements over basic binary swap:
//! - UTF-8 BOM for PowerShell 5.1 non-ASCII path safety.
//! - Normalizes `\\?\` / `\\?\UNC\` verbatim paths from `std::fs::canonicalize`.
//! - Disables `Write-Progress` and uses `.NET ZipFile` (fallback `Expand-Archive`).
//! - Retries file operations to tolerate transient OS/antivirus file locks.
//! - Syncs updated `assets/` directory from the release `.zip` while preserving
//!   `AimRust.config\`, `portable.ini`, and `portable.txt`.
//! - Updates versioned `.exe` filenames (`AimRust-0.1.4.exe` -> `AimRust-0.1.5.exe`)
//!   while keeping unversioned `AimRust.exe` intact.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use super::version::resolve_target_version;

pub const APPLY_SCRIPT_FILENAME: &str = "apply-update.ps1";

#[cfg(windows)]
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Strips Windows verbatim path prefixes (`\\?\` or `\\?\UNC\`) returned by `std::fs::canonicalize`.
pub fn normalize_windows_path(path: &Path) -> PathBuf {
    let raw = path.to_string_lossy();
    if let Some(unc) = raw.strip_prefix(r"\\?\UNC\") {
        PathBuf::from(format!(r"\\{unc}"))
    } else if let Some(stripped) = raw.strip_prefix(r"\\?\") {
        PathBuf::from(stripped)
    } else {
        path.to_path_buf()
    }
}

fn escape_ps_single_quoted(value: &str) -> String {
    value.replace('\'', "''")
}

#[cfg(target_os = "windows")]
fn resolve_powershell_exe() -> PathBuf {
    if let Ok(system_root) = std::env::var("SystemRoot") {
        let candidate = PathBuf::from(system_root)
            .join("System32")
            .join("WindowsPowerShell")
            .join("v1.0")
            .join("powershell.exe");
        if candidate.is_file() {
            return candidate;
        }
    }
    PathBuf::from("powershell.exe")
}

/// Generates the Windows portable apply/rollback PowerShell helper script.
pub fn build_apply_script_with_version(
    artifact_filename: &str,
    target_version: Option<&str>,
) -> String {
    let escaped_artifact = escape_ps_single_quoted(artifact_filename);
    let normalized_version =
        resolve_target_version(artifact_filename, target_version).unwrap_or_default();
    let escaped_version = escape_ps_single_quoted(&normalized_version);
    let is_zip = artifact_filename.to_ascii_lowercase().ends_with(".zip");

    let prepare_new_exe = if is_zip {
        format!(
            "$ZipPath = [System.IO.Path]::Combine($ScriptDir, '{escaped_artifact}')\r\n\
             $ExtractDir = [System.IO.Path]::Combine($ScriptDir, \"extracted\")\r\n\
             if (Test-Path -LiteralPath $ExtractDir) {{ Remove-Item -LiteralPath $ExtractDir -Recurse -Force }}\r\n\
             Write-UpdateLog \"Extracting $ZipPath to $ExtractDir\"\r\n\
             try {{\r\n\
                 Add-Type -AssemblyName System.IO.Compression.FileSystem\r\n\
                 [System.IO.Compression.ZipFile]::ExtractToDirectory($ZipPath, $ExtractDir)\r\n\
             }} catch {{\r\n\
                 Write-UpdateLog \"ZipFile fallback to Expand-Archive: $($_.Exception.Message)\"\r\n\
                 Expand-Archive -LiteralPath $ZipPath -DestinationPath $ExtractDir -Force\r\n\
             }}\r\n\
             $NewExe = [System.IO.Path]::Combine($ExtractDir, \"AimRust.exe\")\r\n\
             if (-not (Test-Path -LiteralPath $NewExe)) {{\r\n\
                 $DetectedExe = Get-ChildItem -LiteralPath $ExtractDir -Filter \"*.exe\" -Recurse | Select-Object -First 1\r\n\
                 if ($DetectedExe) {{ $NewExe = $DetectedExe.FullName }}\r\n\
             }}"
        )
    } else {
        format!(
            "$ExtractDir = $null\r\n\
             $NewExe = [System.IO.Path]::Combine($ScriptDir, '{escaped_artifact}')"
        )
    };

    format!(
        "\u{FEFF}# AimRust - Windows Portable Update Apply & Rollback Helper\r\n\
# Never touches AimRust.config\\, portable.ini, or portable.txt.\r\n\
param(\r\n\
    [string]$AppDir = \"\",\r\n\
    [string]$TargetExe = \"\",\r\n\
    [int]$WaitPid = 0,\r\n\
    [switch]$NoLaunch\r\n\
)\r\n\
$ErrorActionPreference = \"Stop\"\r\n\
$ProgressPreference = \"SilentlyContinue\"\r\n\
\r\n\
function Normalize-WinPath([string]$Value) {{\r\n\
    if ([string]::IsNullOrWhiteSpace($Value)) {{ return $Value }}\r\n\
    if ($Value.StartsWith(\"\\\\?\\UNC\\\")) {{ return \"\\\\\" + $Value.Substring(8) }}\r\n\
    if ($Value.StartsWith(\"\\\\?\\\")) {{ return $Value.Substring(4) }}\r\n\
    return $Value\r\n\
}}\r\n\
\r\n\
$ScriptDir = Normalize-WinPath $PSScriptRoot\r\n\
$AppDir = Normalize-WinPath $AppDir\r\n\
$TargetExe = Normalize-WinPath $TargetExe\r\n\
$LogFile = [System.IO.Path]::Combine($ScriptDir, \"apply-update.log\")\r\n\
\r\n\
function Write-UpdateLog([string]$Message) {{\r\n\
    try {{\r\n\
        $stamp = (Get-Date).ToString(\"o\")\r\n\
        Add-Content -LiteralPath $LogFile -Value \"[$stamp] $Message\" -Encoding UTF8\r\n\
    }} catch {{}}\r\n\
}}\r\n\
\r\n\
function Invoke-WithRetry([scriptblock]$Action, [int]$MaxAttempts = 20, [int]$DelayMs = 500) {{\r\n\
    for ($attempt = 1; $attempt -le $MaxAttempts; $attempt++) {{\r\n\
        try {{\r\n\
            & $Action\r\n\
            return\r\n\
        }} catch {{\r\n\
            if ($attempt -ge $MaxAttempts) {{ throw }}\r\n\
            Start-Sleep -Milliseconds $DelayMs\r\n\
        }}\r\n\
    }}\r\n\
}}\r\n\
\r\n\
Write-UpdateLog \"Starting AimRust Windows update helper (WaitPid=$WaitPid, TargetExe=$TargetExe)\"\r\n\
\r\n\
if ($WaitPid -gt 0) {{\r\n\
    for ($i = 0; $i -lt 60; $i++) {{\r\n\
        if (-not (Get-Process -Id $WaitPid -ErrorAction SilentlyContinue)) {{ break }}\r\n\
        Start-Sleep -Milliseconds 500\r\n\
    }}\r\n\
    Start-Sleep -Milliseconds 300\r\n\
}}\r\n\
\r\n\
if ([string]::IsNullOrWhiteSpace($TargetExe)) {{\r\n\
    if ([string]::IsNullOrWhiteSpace($AppDir)) {{ throw \"Either -TargetExe or -AppDir must be provided.\" }}\r\n\
    $TargetExe = [System.IO.Path]::Combine($AppDir, \"AimRust.exe\")\r\n\
}} else {{\r\n\
    if ([string]::IsNullOrWhiteSpace($AppDir)) {{ $AppDir = [System.IO.Path]::GetDirectoryName($TargetExe) }}\r\n\
}}\r\n\
\r\n\
$NewVersion = '{escaped_version}'\r\n\
$TargetLeaf = [System.IO.Path]::GetFileName($TargetExe)\r\n\
$DestLeaf = $TargetLeaf\r\n\
if (-not [string]::IsNullOrWhiteSpace($NewVersion)) {{\r\n\
    $VersionRegex = [regex]'(^|[^0-9A-Za-z])([vV]?)\\d+\\.\\d+\\.\\d+(?:-(?:alpha|beta|rc|pre|dev)[0-9A-Za-z.]*)?(?=[._-]|$)'\r\n\
    $DestLeaf = $VersionRegex.Replace($TargetLeaf, ('${{1}}${{2}}' + $NewVersion), 1)\r\n\
}}\r\n\
$DestExe = [System.IO.Path]::Combine($AppDir, $DestLeaf)\r\n\
\r\n\
{prepare_new_exe}\r\n\
if (-not (Test-Path -LiteralPath $NewExe)) {{ throw \"Staged executable not found at $NewExe\" }}\r\n\
if ((Get-Item -LiteralPath $NewExe).Length -le 0) {{ throw \"Staged executable is empty at $NewExe\" }}\r\n\
\r\n\
$RollbackExe = \"$TargetExe.rollback_bak\"\r\n\
$StagingExe = \"$DestExe.updating_tmp\"\r\n\
\r\n\
if (Test-Path -LiteralPath $RollbackExe) {{ Invoke-WithRetry {{ Remove-Item -LiteralPath $RollbackExe -Force }} }}\r\n\
if (Test-Path -LiteralPath $StagingExe) {{ Remove-Item -LiteralPath $StagingExe -Force }}\r\n\
\r\n\
Invoke-WithRetry {{ Copy-Item -LiteralPath $NewExe -Destination $StagingExe -Force }}\r\n\
if ((Get-Item -LiteralPath $StagingExe).Length -le 0) {{ throw \"Copied staged executable is empty.\" }}\r\n\
\r\n\
if (Test-Path -LiteralPath $TargetExe) {{\r\n\
    Invoke-WithRetry {{ Move-Item -LiteralPath $TargetExe -Destination $RollbackExe -Force }}\r\n\
}}\r\n\
\r\n\
try {{\r\n\
    if (($DestExe -ne $TargetExe) -and (Test-Path -LiteralPath $DestExe)) {{\r\n\
        Invoke-WithRetry {{ Remove-Item -LiteralPath $DestExe -Force }}\r\n\
    }}\r\n\
    Invoke-WithRetry {{ Move-Item -LiteralPath $StagingExe -Destination $DestExe -Force }}\r\n\
    Unblock-File -LiteralPath $DestExe -ErrorAction SilentlyContinue\r\n\
    if ($ExtractDir -and (Test-Path -LiteralPath $ExtractDir)) {{\r\n\
        $ExtractRoot = [System.IO.Path]::GetDirectoryName($NewExe)\r\n\
        $NewAssets = [System.IO.Path]::Combine($ExtractRoot, \"assets\")\r\n\
        if (Test-Path -LiteralPath $NewAssets) {{\r\n\
            $DestAssets = [System.IO.Path]::Combine($AppDir, \"assets\")\r\n\
            New-Item -ItemType Directory -Force -Path $DestAssets | Out-Null\r\n\
            Get-ChildItem -LiteralPath $NewAssets | ForEach-Object {{ Copy-Item -LiteralPath $_.FullName -Destination $DestAssets -Recurse -Force }}\r\n\
            Write-UpdateLog \"Synced updated assets/ into $DestAssets\"\r\n\
        }}\r\n\
    }}\r\n\
    if (-not $NoLaunch) {{\r\n\
        Write-UpdateLog \"Launching updated AimRust: $DestExe\"\r\n\
        Start-Process -FilePath $DestExe -WorkingDirectory $AppDir\r\n\
    }}\r\n\
    Write-UpdateLog \"Update applied successfully to $DestExe\"\r\n\
}} catch {{\r\n\
    Write-UpdateLog \"Update failed: $($_.Exception.Message). Rolling back...\"\r\n\
    try {{ if (Test-Path -LiteralPath $StagingExe) {{ Remove-Item -LiteralPath $StagingExe -Force }} }} catch {{}}\r\n\
    if ($DestExe -ne $TargetExe) {{\r\n\
        try {{ if (Test-Path -LiteralPath $DestExe) {{ Remove-Item -LiteralPath $DestExe -Force }} }} catch {{}}\r\n\
    }}\r\n\
    if (Test-Path -LiteralPath $RollbackExe) {{\r\n\
        try {{ Invoke-WithRetry {{ Move-Item -LiteralPath $RollbackExe -Destination $TargetExe -Force }} 5 300 }} catch {{}}\r\n\
    }}\r\n\
    throw\r\n\
}}\r\n\
\r\n\
try {{ if ($ExtractDir -and (Test-Path -LiteralPath $ExtractDir)) {{ Remove-Item -LiteralPath $ExtractDir -Recurse -Force }} }} catch {{}}\r\n\
try {{ if (Test-Path -LiteralPath $RollbackExe) {{ Invoke-WithRetry {{ Remove-Item -LiteralPath $RollbackExe -Force }} 10 300 }} }} catch {{}}\r\n"
    )
}

/// Spawns the staged Windows PowerShell helper script detached so AimRust can exit cleanly.
#[cfg(target_os = "windows")]
pub fn launch_staged_update(apply_script_path: &Path) -> Result<(), String> {
    let script_path = normalize_windows_path(apply_script_path);
    if !script_path.is_file() {
        return Err("Staged Windows update script was not found.".into());
    }

    let target_exe = std::env::current_exe()
        .map(|p| normalize_windows_path(&p))
        .map_err(|_| "Unable to determine current Windows executable path.".to_string())?;
    let app_dir = target_exe
        .parent()
        .map(normalize_windows_path)
        .ok_or_else(|| "Unable to determine application directory.".to_string())?;
    let pid = std::process::id().to_string();

    let mut command = Command::new(resolve_powershell_exe());
    command
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&script_path)
        .arg("-AppDir")
        .arg(&app_dir)
        .arg("-TargetExe")
        .arg(&target_exe)
        .arg("-WaitPid")
        .arg(&pid)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .creation_flags(CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW);

    command
        .spawn()
        .map_err(|err| format!("Failed to launch Windows update helper script: {err}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_windows_verbatim_paths() {
        assert_eq!(
            normalize_windows_path(Path::new(r"\\?\C:\Games\AimRust\apply-update.ps1")),
            PathBuf::from(r"C:\Games\AimRust\apply-update.ps1")
        );
        assert_eq!(
            normalize_windows_path(Path::new(r"\\?\UNC\server\share\AimRust.exe")),
            PathBuf::from(r"\\server\share\AimRust.exe")
        );
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn powershell_script_swaps_exe_syncs_assets_and_preserves_config() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("aimrust_upd_win_{nanos}"));
        let app_dir = root.join("AimRust [Portable]");
        let cfg_dir = app_dir.join("AimRust.config");
        let staged_dir = cfg_dir.join("updates").join("staged").join("v0.1.5");
        let zip_src = root.join("zip_src");
        std::fs::create_dir_all(&staged_dir).unwrap();
        std::fs::create_dir_all(zip_src.join("assets").join("models")).unwrap();

        let target_exe = app_dir.join("AimRust.exe");
        let settings_file = cfg_dir.join("settings.toml");
        std::fs::write(&target_exe, b"OLD_EXE_0_1_4").unwrap();
        std::fs::write(&settings_file, b"sens = 1.25").unwrap();
        std::fs::write(zip_src.join("AimRust.exe"), b"NEW_EXE_0_1_5").unwrap();
        std::fs::write(zip_src.join("assets").join("models").join("pistol.glb"), b"GLB_V2").unwrap();

        let zip_name = "AimRust-0.1.5-windows-x86_64.zip";
        let zip_path = staged_dir.join(zip_name);
        let zip_status = Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-Command",
                "$ProgressPreference='SilentlyContinue'; Add-Type -AssemblyName System.IO.Compression.FileSystem; [System.IO.Compression.ZipFile]::CreateFromDirectory($env:Z_SRC, $env:Z_DST)",
            ])
            .env("Z_SRC", &zip_src)
            .env("Z_DST", &zip_path)
            .status()
            .unwrap();
        assert!(zip_status.success());

        let script_body = build_apply_script_with_version(zip_name, Some("0.1.5"));
        let script_path = staged_dir.join(APPLY_SCRIPT_FILENAME);
        std::fs::write(&script_path, script_body).unwrap();

        let canon_script = std::fs::canonicalize(&script_path).unwrap();
        let out = Command::new("powershell.exe")
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-WindowStyle", "Hidden", "-File"])
            .arg(&canon_script)
            .arg("-AppDir")
            .arg(&app_dir)
            .arg("-TargetExe")
            .arg(&target_exe)
            .arg("-NoLaunch")
            .output()
            .unwrap();

        assert!(
            out.status.success(),
            "apply-update.ps1 failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(std::fs::read(&target_exe).unwrap(), b"NEW_EXE_0_1_5");
        assert_eq!(
            std::fs::read(app_dir.join("assets").join("models").join("pistol.glb")).unwrap(),
            b"GLB_V2"
        );
        assert_eq!(std::fs::read(&settings_file).unwrap(), b"sens = 1.25");

        let _ = std::fs::remove_dir_all(&root);
    }
}
