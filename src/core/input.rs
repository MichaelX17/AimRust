use bevy::input::mouse::{MouseButton, MouseMotion};
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow, WindowFocused};

use crate::core::ads::{AdsState, HEADHUNTER_ZOOM_RATIO};
use crate::core::camera::{PlayerCamera, PLAYER_POS};
use crate::core::config::Settings;
use crate::core::hit::GameplaySet;
use crate::core::state::AppState;

/// Degrees per mouse count at sensitivity 1.0.
pub const BASE_DEG_PER_COUNT: f32 = 0.022;

/// Accumulated look angles in degrees.
#[derive(Resource, Default)]
pub struct PlayerLook {
    pub yaw: f32,
    pub pitch: f32,
}

/// When true the cursor is free and look/fire are disabled.
#[derive(Resource, Default)]
pub struct CursorFree(pub bool);

/// Ephemeral sensitivity override used by Adaptive Sensitivity Finder blinded trials.
/// Never mutates `Settings.sens` so the user's saved config cannot be polluted.
#[derive(Resource, Default)]
pub struct SensitivityOverride(pub Option<f32>);

/// Raw mouse delta accumulated during the current gameplay frame (for behavioral telemetry).
#[derive(Resource, Default)]
pub struct FrameMouseDelta(pub Vec2);

/// Sent on left click in gameplay (consumed by hit detection).
#[derive(Message)]
pub struct Shot;

pub struct InputPlugin;

fn in_active_play(state: Res<State<AppState>>) -> bool {
    matches!(*state.get(), AppState::Playing | AppState::SensFinderPlaying)
}

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PlayerLook>()
            .init_resource::<CursorFree>()
            .init_resource::<SensitivityOverride>()
            .init_resource::<FrameMouseDelta>()
            .add_message::<Shot>()
            .add_systems(OnEnter(AppState::Countdown), reset_look)
            .add_systems(OnEnter(AppState::SensFinderSetup), reset_look)
            .add_systems(Update, (sync_cursor, update_fov))
            .add_systems(
                Update,
                (mouse_look.after(sync_cursor), shoot)
                    .chain()
                    .in_set(GameplaySet::Input)
                    .run_if(in_active_play),
            );
    }
}

fn reset_look(
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
) {
    *look = PlayerLook::default();
    if let Some(mut transform) = cameras.iter_mut().next() {
        transform.translation = PLAYER_POS;
        transform.rotation = Quat::IDENTITY;
    }
}

/// Grabs/hides the cursor during Countdown and Playing, frees it elsewhere.
/// Also re-locks cursor on focus regain so Alt-Tab during play does not leave it unlocked.
fn sync_cursor(
    state: Res<State<AppState>>,
    calib: Option<Res<crate::core::sens_finder::calibration::DpiCalibrationState>>,
    mut cursor_free: ResMut<CursorFree>,
    mut focus_events: MessageReader<WindowFocused>,
    mut cursors: Query<&mut CursorOptions, With<PrimaryWindow>>,
) {
    let regained_focus = focus_events.read().any(|e| e.focused);
    let calib_changed = calib.as_ref().is_some_and(|c| c.is_changed());
    if !state.is_changed() && !regained_focus && !calib_changed {
        return;
    }

    let calib_capturing = calib.as_ref().is_some_and(|c| c.capturing);
    let in_game = matches!(
        *state.get(),
        AppState::Countdown | AppState::Resuming | AppState::Playing | AppState::SensFinderPlaying
    ) || calib_capturing;
    if state.is_changed() || calib_changed {
        cursor_free.0 = !in_game;
    }

    let should_lock = in_game && !cursor_free.0;
    for mut cursor in &mut cursors {
        cursor.visible = !should_lock;
        cursor.grab_mode = if should_lock {
            CursorGrabMode::Locked
        } else {
            CursorGrabMode::None
        };
    }
}

#[allow(clippy::too_many_arguments)]
pub fn mouse_look(
    settings: Res<Settings>,
    sens_override: Res<SensitivityOverride>,
    cursor_free: Res<CursorFree>,
    ads: Res<AdsState>,
    mut look: ResMut<PlayerLook>,
    mut frame_delta: ResMut<FrameMouseDelta>,
    mut motion: MessageReader<MouseMotion>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
) {
    if cursor_free.0 {
        frame_delta.0 = Vec2::ZERO;
        motion.clear();
        return;
    }

    let mut delta = Vec2::ZERO;
    for event in motion.read() {
        delta += event.delta;
    }
    frame_delta.0 = delta;
    if delta == Vec2::ZERO {
        return;
    }

    let zoom = 1.0 + (HEADHUNTER_ZOOM_RATIO - 1.0) * ads.progress;
    let active_sens = sens_override.0.unwrap_or(settings.sens);
    let deg = (active_sens / zoom) * BASE_DEG_PER_COUNT;
    look.yaw = (look.yaw - delta.x * deg + 180.0).rem_euclid(360.0) - 180.0;
    look.pitch = (look.pitch - delta.y * deg).clamp(-89.0, 89.0);

    if let Some(mut transform) = cameras.iter_mut().next() {
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            look.yaw.to_radians(),
            look.pitch.to_radians(),
            0.0,
        );
    }
}

/// Derives the vertical FOV from the horizontal FOV and window aspect.
fn update_fov(
    settings: Res<Settings>,
    ads: Res<AdsState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Projection, With<PlayerCamera>>,
    mut applied: Local<Option<(f32, f32)>>,
) {
    if ads.progress > 0.0 {
        return;
    }
    let Some(window) = windows.iter().next() else {
        return;
    };
    let aspect = window.width().max(1.0) / window.height().max(1.0);
    let fov_h = settings.fov_h.clamp(30.0, 160.0);

    if *applied == Some((fov_h, aspect)) {
        return;
    }
    *applied = Some((fov_h, aspect));

    let half_h = fov_h.to_radians() * 0.5;
    let vertical = 2.0 * (half_h.tan() / aspect).atan();

    for mut projection in &mut cameras {
        if let Projection::Perspective(perspective) = &mut *projection {
            perspective.fov = vertical;
        }
    }
}

fn shoot(
    time: Res<Time>,
    buttons: Res<ButtonInput<MouseButton>>,
    cursor_free: Res<CursorFree>,
    mut ads_state: ResMut<crate::core::settings::HeadhunterAdsState>,
    mut shots: MessageWriter<Shot>,
) {
    if !ads_state.fire_cooldown.is_finished() {
        ads_state.fire_cooldown.tick(time.delta());
    }

    if cursor_free.0 || !buttons.just_pressed(MouseButton::Left) {
        return;
    }

    if ads_state.is_ads {
        // Enforce 0.25s cadence in ADS
        if !ads_state.fire_cooldown.is_finished() {
            return;
        }
        ads_state.fire_cooldown.reset();
        ads_state.gun_kick_timer.reset();
    }

    shots.write(Shot);
}
