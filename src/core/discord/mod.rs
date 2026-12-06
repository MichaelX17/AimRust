//! Discord Rich Presence integration for AimRust.
//!
//! Runs Discord Local IPC on a dedicated background thread over a bounded channel so the main
//! render/input loop never stalls and clean `OP_CLOSE` shutdown runs on exit.

mod activity;
mod ipc;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, SyncSender};
use std::thread::JoinHandle;
use std::time::Duration;

use bevy::prelude::*;

use crate::core::hit::GameplaySet;
use crate::core::paths;
use crate::core::round::RoundTimer;
use crate::core::score::RoundScore;
use crate::core::state::AppState;
use crate::core::task_api::{SelectedTask, TaskRegistry};
use crate::core::ui::pause::PendingRestart;

use activity::{build_activity, unix_now_secs};
use ipc::{ActivityPayload, DiscordIpcClient};

/// Discord Developer Portal Application ID for AimRust Rich Presence.
pub const DEFAULT_DISCORD_APP_ID: &str = "1575133841885102090";

/// Rich Presence Art Asset key uploaded in the Discord Developer Portal (`aim-rust.png`).
pub const LARGE_IMAGE_KEY: &str = "aim_rust_logo";
pub const LARGE_IMAGE_TEXT: &str = "AimRust";

const INITIAL_RECONNECT_INTERVAL: Duration = Duration::from_secs(10);
const MAX_RECONNECT_INTERVAL: Duration = Duration::from_secs(60);

pub struct DiscordPresencePlugin;

impl Plugin for DiscordPresencePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, init_discord_presence).add_systems(
            Update,
            sync_discord_presence
                .after(GameplaySet::RoundTick)
                .run_if(resource_exists::<DiscordPresence>),
        );
    }
}

#[derive(Resource)]
struct DiscordPresence {
    tx: Option<SyncSender<ActivityPayload>>,
    shutdown: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
    session_start: u64,
    last_sent: Option<ActivityPayload>,
}

impl Drop for DiscordPresence {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        self.tx.take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn resolve_client_id() -> Option<String> {
    if let Ok(env_id) = std::env::var("AIMRUST_DISCORD_APP_ID") {
        let trimmed = env_id.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_owned());
        }
    }

    if let Some(path) = paths::config_file_path("discord_app_id.txt")
        && let Ok(contents) = std::fs::read_to_string(path)
    {
        let trimmed = contents.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_owned());
        }
    }

    let default_id = DEFAULT_DISCORD_APP_ID.trim();
    if !default_id.is_empty() {
        return Some(default_id.to_owned());
    }

    None
}

fn init_discord_presence(mut commands: Commands) {
    let Some(client_id) = resolve_client_id() else {
        info!(
            "Discord Rich Presence inactive: set DEFAULT_DISCORD_APP_ID, AIMRUST_DISCORD_APP_ID, or discord_app_id.txt"
        );
        return;
    };

    let (tx, rx) = mpsc::sync_channel::<ActivityPayload>(16);
    let shutdown = Arc::new(AtomicBool::new(false));
    let worker_shutdown = Arc::clone(&shutdown);
    let spawn_result = std::thread::Builder::new()
        .name("aimrust-discord-rpc".into())
        .spawn(move || rpc_worker(client_id, rx, worker_shutdown));

    let worker = match spawn_result {
        Ok(handle) => handle,
        Err(err) => {
            warn!("Failed to spawn Discord RPC worker thread: {err}");
            return;
        }
    };

    let session_start = unix_now_secs();
    let initial = ActivityPayload {
        details: "In Main Menu".into(),
        state: "Ready to train".into(),
        start_timestamp: Some(session_start),
        end_timestamp: None,
        large_image: LARGE_IMAGE_KEY,
        large_text: LARGE_IMAGE_TEXT,
    };
    let _ = tx.try_send(initial.clone());

    commands.insert_resource(DiscordPresence {
        tx: Some(tx),
        shutdown,
        worker: Some(worker),
        session_start,
        last_sent: Some(initial),
    });
}

fn rpc_worker(
    client_id: String,
    rx: mpsc::Receiver<ActivityPayload>,
    shutdown: Arc<AtomicBool>,
) {
    let mut client: Option<DiscordIpcClient> = None;
    let mut latest_activity: Option<ActivityPayload> = None;
    let mut reconnect_wait = INITIAL_RECONNECT_INTERVAL;

    loop {
        if shutdown.load(Ordering::Relaxed) {
            break;
        }
        match rx.recv_timeout(reconnect_wait) {
            Ok(mut activity) => {
                while let Ok(newer) = rx.try_recv() {
                    activity = newer;
                }
                latest_activity = Some(activity);
                push_activity(&client_id, &mut client, latest_activity.as_ref(), &shutdown);
                if client.is_some() {
                    reconnect_wait = INITIAL_RECONNECT_INTERVAL;
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if !shutdown.load(Ordering::Relaxed)
                    && client.is_none()
                    && latest_activity.is_some()
                {
                    push_activity(&client_id, &mut client, latest_activity.as_ref(), &shutdown);
                    if client.is_some() {
                        reconnect_wait = INITIAL_RECONNECT_INTERVAL;
                    } else {
                        reconnect_wait = (reconnect_wait * 2).min(MAX_RECONNECT_INTERVAL);
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => break,
        }
    }

    if let Some(active) = client {
        active.close();
    }
}

fn push_activity(
    client_id: &str,
    client: &mut Option<DiscordIpcClient>,
    activity: Option<&ActivityPayload>,
    shutdown: &AtomicBool,
) {
    let Some(activity) = activity else {
        return;
    };
    if shutdown.load(Ordering::Relaxed) {
        return;
    }

    if client.is_none() {
        match DiscordIpcClient::connect(client_id, shutdown) {
            Ok(connected) => *client = Some(connected),
            Err(_) => return,
        }
    }

    if let Some(conn) = client.as_mut()
        && conn.set_activity(activity).is_err()
    {
        *client = None;
    }
}

#[allow(clippy::too_many_arguments)]
fn sync_discord_presence(
    state: Res<State<AppState>>,
    selected: Res<SelectedTask>,
    registry: Res<TaskRegistry>,
    timer: Res<RoundTimer>,
    score: Res<RoundScore>,
    pending_restart: Option<Res<PendingRestart>>,
    mut presence: ResMut<DiscordPresence>,
) {
    if !state.is_changed() && !selected.is_changed() {
        return;
    }

    if *state.get() == AppState::Menu && pending_restart.is_some_and(|p| p.0) {
        return;
    }

    let next = build_activity(
        *state.get(),
        &selected,
        &registry,
        &timer,
        &score,
        presence.session_start,
    );

    if presence.last_sent.as_ref() == Some(&next) {
        return;
    }

    if let Some(tx) = presence.tx.as_ref()
        && tx.try_send(next.clone()).is_ok()
    {
        presence.last_sent = Some(next);
    }
}
