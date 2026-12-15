//! Cross-platform (Windows + Linux) self-updater for AimRust.
//!
//! Zero external crate dependencies:
//! - Checks GitHub Releases (`MichaelX17/AimRust`) in a background thread on startup (silent)
//!   and on user demand.
//! - Streams release artifacts directly to `.part` on disk with live progress reporting.
//! - Verifies mandatory SHA-256 checksums using a pure-Rust streaming FIPS 180-4 hasher.
//! - Creates a pre-update safety backup of `settings.toml` & `scores.toml` before staging.
//! - Generates atomic OS-specific apply/rollback helpers (`apply-update.ps1` / `apply-update.sh`).

pub mod github;
pub mod json;
pub mod linux;
pub mod sha256;
pub mod stage;
pub mod version;
pub mod windows;

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass};

use crate::core::config::Settings;
use crate::core::ui::update_modal::{self, UpdateUiAction, UpdateUiSnapshot};

use github::FetchError;
use version::{VersionComparison, compare_versions, current_platform_key};

pub const GITHUB_REPO: &str = "MichaelX17/AimRust";
pub const GITHUB_RELEASES_URL: &str = "https://github.com/MichaelX17/AimRust/releases";
pub const GITHUB_API_LATEST_URL: &str =
    "https://api.github.com/repos/MichaelX17/AimRust/releases/latest";

/// Metadata for a verified GitHub release candidate matching the current platform.
#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub artifact_filename: String,
    pub download_url: String,
    pub sha256_url: String,
    pub size_bytes: u64,
}

/// Verified, staged update artifact + pre-update safety backup ready to install.
#[derive(Debug, Clone)]
pub struct StagedUpdate {
    pub version: String,
    pub apply_script_path: PathBuf,
    pub sha256: String,
}

/// Current lifecycle phase of the in-app updater.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdaterPhase {
    Idle,
    Checking { silent: bool },
    UpToDate,
    UpdateAvailable,
    Downloading { downloaded: u64, total: u64 },
    Verifying,
    ReadyToInstall,
    Offline,
    Error,
}

pub(crate) enum WorkerEvent {
    CheckComplete {
        silent: bool,
        outcome: CheckOutcome,
    },
    DownloadProgress {
        downloaded: u64,
        total: u64,
    },
    Verifying,
    Staged(StagedUpdate),
    Failed(String),
}

pub(crate) enum CheckOutcome {
    UpToDate { message: String },
    Available(ReleaseInfo),
    Offline(String),
    Error(String),
}

#[derive(Resource)]
pub struct UpdaterState {
    pub current_version: String,
    pub platform_key: String,
    pub phase: UpdaterPhase,
    pub status_message: String,
    pub release: Option<ReleaseInfo>,
    pub staged: Option<StagedUpdate>,
    rx: Option<Mutex<Receiver<WorkerEvent>>>,
}

impl Default for UpdaterState {
    fn default() -> Self {
        let current_version = env!("CARGO_PKG_VERSION").to_string();
        let platform_key = current_platform_key();
        Self {
            current_version,
            platform_key,
            phase: UpdaterPhase::Idle,
            status_message: "Click Check for Updates to query GitHub Releases.".into(),
            release: None,
            staged: None,
            rx: None,
        }
    }
}

impl UpdaterState {
    pub fn start_check(&mut self, silent: bool) {
        if matches!(
            self.phase,
            UpdaterPhase::Checking { .. }
                | UpdaterPhase::Downloading { .. }
                | UpdaterPhase::Verifying
        ) {
            return;
        }
        self.phase = UpdaterPhase::Checking { silent };
        if !silent {
            self.status_message = "Checking GitHub Releases...".into();
        }
        let (tx, rx) = mpsc::channel();
        self.rx = Some(Mutex::new(rx));

        let current_ver = self.current_version.clone();
        let platform_key = self.platform_key.clone();
        thread::spawn(move || {
            let outcome = run_check_blocking(&current_ver, &platform_key);
            let _ = tx.send(WorkerEvent::CheckComplete { silent, outcome });
        });
    }

    pub fn start_download(&mut self) {
        let Some(release) = self.release.clone() else {
            return;
        };
        if matches!(
            self.phase,
            UpdaterPhase::Downloading { .. } | UpdaterPhase::Verifying
        ) {
            return;
        }
        self.phase = UpdaterPhase::Downloading {
            downloaded: 0,
            total: release.size_bytes,
        };
        self.status_message = format!("Downloading {}...", release.artifact_filename);

        let (tx, rx) = mpsc::channel();
        self.rx = Some(Mutex::new(rx));

        let platform_key = self.platform_key.clone();
        thread::spawn(move || {
            match run_download_and_stage_blocking(&release, &platform_key, &tx) {
                Ok(staged) => {
                    let _ = tx.send(WorkerEvent::Staged(staged));
                }
                Err(msg) => {
                    let _ = tx.send(WorkerEvent::Failed(msg));
                }
            }
        });
    }

    fn to_ui_snapshot(&self, auto_update_check: bool) -> UpdateUiSnapshot {
        UpdateUiSnapshot {
            current_version: self.current_version.clone(),
            platform_key: self.platform_key.clone(),
            auto_update_check,
            phase: self.phase.clone(),
            status_message: self.status_message.clone(),
            latest_version: self.release.as_ref().map(|r| r.version.clone()),
            release_notes: self.release.as_ref().map(|r| r.notes.clone()),
            artifact_filename: self.release.as_ref().map(|r| r.artifact_filename.clone()),
            size_bytes: self.release.as_ref().map(|r| r.size_bytes).unwrap_or(0),
            verified_sha256: self.staged.as_ref().map(|s| s.sha256.clone()),
        }
    }
}

fn run_check_blocking(current_ver: &str, platform_key: &str) -> CheckOutcome {
    let release = match github::fetch_latest_release() {
        Ok(r) => r,
        Err(FetchError::Offline(msg)) => return CheckOutcome::Offline(msg),
        Err(FetchError::NotFound) => {
            return CheckOutcome::UpToDate {
                message: "No GitHub Release has been published yet.".into(),
            };
        }
        Err(FetchError::RateLimited) => {
            return CheckOutcome::Error(
                "GitHub API rate limit reached. Try again later or open GitHub Releases.".into(),
            );
        }
        Err(FetchError::Failed(msg)) => return CheckOutcome::Error(msg),
    };

    match compare_versions(current_ver, &release.tag_name) {
        Ok(VersionComparison::UpdateAvailable) => {
            match github::select_release_for_platform(&release, platform_key) {
                Ok(info) => CheckOutcome::Available(info),
                Err(msg) => CheckOutcome::Error(msg),
            }
        }
        Ok(VersionComparison::UpToDate) | Ok(VersionComparison::DowngradeRejected) => {
            CheckOutcome::UpToDate {
                message: format!("You are running the latest version (v{current_ver})."),
            }
        }
        Err(msg) => CheckOutcome::Error(msg),
    }
}

fn run_download_and_stage_blocking(
    release: &ReleaseInfo,
    platform_key: &str,
    tx: &mpsc::Sender<WorkerEvent>,
) -> Result<StagedUpdate, String> {
    let updates_root = stage::updates_root_dir()?;

    // 1. Fetch official .sha256 checksum file first
    let sha_text = github::fetch_text(&release.sha256_url, 20)
        .map_err(|_| "Failed to fetch release SHA-256 checksum file.".to_string())?;
    let expected_sha = sha256::parse_sha256_text(&sha_text)?;

    // 2. Stream artifact directly to a temporary .part file on disk
    let tmp_dir = stage::safe_join_child(&updates_root, "tmp")?;
    std::fs::create_dir_all(&tmp_dir)
        .map_err(|e| format!("Failed to create temporary download directory: {e}"))?;
    let part_path = stage::safe_join_child(&tmp_dir, &format!("{}.part", release.artifact_filename))?;
    let _ = std::fs::remove_file(&part_path);

    if let Err(err) =
        github::download_file_with_progress(&release.download_url, &part_path, release.size_bytes, tx)
    {
        let _ = std::fs::remove_file(&part_path);
        return Err(err);
    }

    // 3. Stream-verify SHA-256 before touching any user config or staged directory
    let _ = tx.send(WorkerEvent::Verifying);
    let actual_sha = sha256::sha256_file(&part_path)?;
    if let Err(err) = sha256::verify_sha256_hex(&actual_sha, &expected_sha) {
        let _ = std::fs::remove_file(&part_path);
        return Err(err);
    }

    // 4. Create pre-update safety backup of settings.toml & scores.toml
    let _backup_dir = stage::create_safety_backup(&updates_root, &release.version)?;

    // 5. Promote atomically into staged/v<version>/ and write OS apply/rollback script
    let (_artifact_path, apply_script_path) = stage::finalize_staged_artifact(
        &updates_root,
        platform_key,
        &release.version,
        &release.artifact_filename,
        &part_path,
    )?;

    Ok(StagedUpdate {
        version: release.version.clone(),
        apply_script_path,
        sha256: actual_sha,
    })
}

pub struct UpdaterPlugin;

impl Plugin for UpdaterPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UpdaterState>()
            .add_systems(Startup, start_silent_startup_check)
            .add_systems(Update, poll_updater_worker)
            .add_systems(EguiPrimaryContextPass, sync_updater_ui_bridge);
    }
}

fn start_silent_startup_check(settings: Res<Settings>, mut state: ResMut<UpdaterState>) {
    if settings.auto_update_check {
        state.start_check(true);
    } else {
        state.status_message =
            "Automatic update checks are disabled (external updater mode).".into();
    }
}

fn poll_updater_worker(mut state: ResMut<UpdaterState>, mut contexts: EguiContexts) {
    let mut events = Vec::new();
    let mut disconnected = false;
    if let Some(rx_mutex) = &state.rx
        && let Ok(rx) = rx_mutex.lock()
    {
        loop {
            match rx.try_recv() {
                Ok(ev) => events.push(ev),
                Err(mpsc::TryRecvError::Empty) => break,
                Err(mpsc::TryRecvError::Disconnected) => {
                    disconnected = true;
                    break;
                }
            }
        }
    }

    let changed = !events.is_empty();
    for ev in events {
        match ev {
            WorkerEvent::CheckComplete { silent, outcome } => {
                match outcome {
                    CheckOutcome::UpToDate { message } => {
                        state.phase = UpdaterPhase::UpToDate;
                        state.status_message = message;
                        state.release = None;
                    }
                    CheckOutcome::Available(info) => {
                        state.status_message = format!(
                            "Version v{} is ready to download ({}).",
                            info.version, info.artifact_filename
                        );
                        state.release = Some(info);
                        state.phase = UpdaterPhase::UpdateAvailable;
                    }
                    CheckOutcome::Offline(msg) => {
                        state.phase = if silent {
                            UpdaterPhase::Idle
                        } else {
                            UpdaterPhase::Offline
                        };
                        state.status_message = msg;
                    }
                    CheckOutcome::Error(msg) => {
                        state.phase = if silent {
                            UpdaterPhase::Idle
                        } else {
                            UpdaterPhase::Error
                        };
                        state.status_message = msg;
                    }
                }
                disconnected = true;
            }
            WorkerEvent::DownloadProgress { downloaded, total } => {
                state.phase = UpdaterPhase::Downloading { downloaded, total };
            }
            WorkerEvent::Verifying => {
                state.phase = UpdaterPhase::Verifying;
                state.status_message = "Verifying SHA-256 checksum & backing up config...".into();
            }
            WorkerEvent::Staged(staged) => {
                state.status_message = format!(
                    "v{} verified (SHA-256 OK) and staged. Pre-update backup saved.",
                    staged.version
                );
                state.staged = Some(staged);
                state.phase = UpdaterPhase::ReadyToInstall;
                disconnected = true;
            }
            WorkerEvent::Failed(msg) => {
                state.status_message = msg;
                state.phase = UpdaterPhase::Error;
                disconnected = true;
            }
        }
    }

    if disconnected {
        state.rx = None;
    }
    if changed && let Ok(ctx) = contexts.ctx_mut() {
        ctx.request_repaint();
    }
}

fn sync_updater_ui_bridge(
    mut contexts: EguiContexts,
    mut state: ResMut<UpdaterState>,
    mut settings: ResMut<Settings>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };

    if let Some(action) = update_modal::take_pending_action(ctx) {
        match action {
            UpdateUiAction::CheckForUpdates => state.start_check(false),
            UpdateUiAction::DownloadAndStage => state.start_download(),
            UpdateUiAction::InstallAndRestart => {
                if let Some(staged) = state.staged.clone() {
                    // Flush current settings to disk before launching the swap helper & exiting.
                    crate::core::config::save_settings(&settings);
                    match stage::launch_verified_staged_update(&staged.apply_script_path) {
                        Ok(()) => {
                            exit.write(AppExit::Success);
                        }
                        Err(err) => {
                            state.status_message = err;
                            state.phase = UpdaterPhase::Error;
                        }
                    }
                }
            }
            UpdateUiAction::OpenReleasesPage => stage::open_releases_page(),
            UpdateUiAction::SetAutoCheck(enabled) => {
                settings.auto_update_check = enabled;
                if !enabled {
                    state.rx = None;
                    state.release = None;
                    if !matches!(state.phase, UpdaterPhase::ReadyToInstall) {
                        state.phase = UpdaterPhase::Idle;
                        state.status_message =
                            "Automatic update checks are disabled (external updater mode).".into();
                    }
                } else {
                    state.status_message =
                        "Automatic update checks enabled. Click Check for Updates to check now."
                            .into();
                }
            }
        }
    }

    if settings.is_changed() && !settings.auto_update_check {
        state.rx = None;
        state.release = None;
        if !matches!(state.phase, UpdaterPhase::ReadyToInstall) {
            state.phase = UpdaterPhase::Idle;
            state.status_message =
                "Automatic update checks are disabled (external updater mode).".into();
        }
    }

    update_modal::store_snapshot(ctx, state.to_ui_snapshot(settings.auto_update_check));
}
