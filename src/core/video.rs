use std::time::{Duration, Instant};

use bevy::diagnostic::FrameCount;
use bevy::prelude::*;
use bevy::window::{
    MonitorSelection, PresentMode, PrimaryWindow, RequestRedraw, VideoModeSelection,
    WindowMode as BevyWindowMode,
};
use bevy::winit::{UpdateMode, WinitSettings};
use bevy_egui::EguiContexts;

use crate::core::camera::PlayerCamera;
use crate::core::config::{BackgroundStyle, Settings, VideoCfg, WindowMode};
use crate::core::state::AppState;
use crate::core::ui::pause::PendingRestart;
use crate::core::ui::results::ResultsTransition;

const IDLE_FOCUSED_POLL: Duration = Duration::from_secs(2);
const IDLE_UNFOCUSED_POLL: Duration = Duration::from_secs(5);
const STARTUP_REVEAL_FRAME: u32 = 1;

/// Resolves the Bevy `PresentMode` from `VideoCfg`.
pub fn bevy_present_mode(video: &VideoCfg) -> PresentMode {
    if video.vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    }
}

/// Resolves the Bevy `WindowMode` from `VideoCfg` (mapping exclusive Fullscreen to
/// compositor `BorderlessFullscreen` on Wayland where exclusive fullscreen is unsupported).
pub fn bevy_window_mode(video: &VideoCfg) -> BevyWindowMode {
    match video.window_mode {
        WindowMode::Windowed => BevyWindowMode::Windowed,
        WindowMode::Borderless => {
            BevyWindowMode::BorderlessFullscreen(MonitorSelection::Current)
        }
        WindowMode::Fullscreen => {
            if is_wayland_session() {
                BevyWindowMode::BorderlessFullscreen(MonitorSelection::Current)
            } else {
                BevyWindowMode::Fullscreen(
                    MonitorSelection::Current,
                    VideoModeSelection::Current,
                )
            }
        }
    }
}

/// Starts winit in `Continuous` mode so initial shader/font/UI frames pump immediately
/// with zero reactive sleep delay; `sync_winit_power_mode` drops into low-power mode once settled.
pub fn initial_winit_settings() -> WinitSettings {
    WinitSettings {
        focused_mode: UpdateMode::Continuous,
        unfocused_mode: UpdateMode::Continuous,
    }
}

/// Reveals the primary window only after the first UI frames (with custom fonts and theme)
/// have rendered into the swapchain, eliminating the startup black screen flash.
pub fn reveal_primary_window(
    frames: Res<FrameCount>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut revealed: Local<bool>,
) {
    if *revealed || frames.0 < STARTUP_REVEAL_FRAME {
        return;
    }
    if let Ok(mut window) = windows.single_mut() {
        crate::core::win_icon::apply_process_window_icon();
        if !window.visible {
            window.visible = true;
        }
        *revealed = true;
    }
}

/// Switches winit between continuous high-FPS rendering during active gameplay
/// (`Countdown`/`Playing`), startup reveal, active UI animations (`ResultsTransition` fade or
/// egui hover/modal animations), and low-power reactive sleep on static UI screens.
#[allow(clippy::too_many_arguments)]
pub fn sync_winit_power_mode(
    frames: Res<FrameCount>,
    state: Res<State<AppState>>,
    next_state: Res<NextState<AppState>>,
    settings: Res<Settings>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    pending_restart: Option<Res<PendingRestart>>,
    results_transition: Option<Res<ResultsTransition>>,
    mut contexts: EguiContexts,
    mut winit_settings: ResMut<WinitSettings>,
    mut redraw: MessageWriter<RequestRedraw>,
    mut settle_frames: Local<u8>,
    mut last_continuous: Local<Option<bool>>,
) {
    let warming_up = frames.0 <= STARTUP_REVEAL_FRAME + 2;
    let state_transitioning =
        state.is_changed() || matches!(*next_state, NextState::Pending(_));
    let interacted = mouse.get_just_pressed().next().is_some()
        || mouse.get_just_released().next().is_some()
        || keys.get_just_pressed().next().is_some()
        || settings.is_changed();

    if state_transitioning {
        *settle_frames = 6;
    } else if interacted {
        *settle_frames = (*settle_frames).max(4);
    }

    let in_gameplay = matches!(
        *state.get(),
        AppState::Countdown | AppState::Resuming | AppState::Playing | AppState::SensFinderPlaying
    ) || pending_restart.is_some_and(|p| p.0);
    let results_fading = *state.get() == AppState::Results
        && results_transition.is_some_and(|t| t.is_fading());
    let egui_animating = contexts
        .ctx_mut()
        .is_ok_and(|ctx| ctx.requested_repaint_last_pass());

    let want_continuous =
        warming_up || in_gameplay || results_fading || egui_animating || *settle_frames > 0;

    if *settle_frames > 0 {
        *settle_frames -= 1;
        redraw.write(RequestRedraw);
    } else if warming_up || results_fading || egui_animating {
        redraw.write(RequestRedraw);
    }

    if *last_continuous == Some(want_continuous) {
        return;
    }
    *last_continuous = Some(want_continuous);

    if want_continuous {
        winit_settings.focused_mode = UpdateMode::Continuous;
        winit_settings.unfocused_mode = UpdateMode::reactive_low_power(Duration::from_millis(250));
    } else {
        winit_settings.focused_mode = UpdateMode::reactive_low_power(IDLE_FOCUSED_POLL);
        winit_settings.unfocused_mode = UpdateMode::reactive_low_power(IDLE_UNFOCUSED_POLL);
    }
}

/// Applies vsync, window mode, and MSAA cleanly:
/// - Window/present mode updates ONLY when `settings.video` changes.
/// - Camera MSAA is automatically disabled (`Msaa::Off`) on fullscreen 2D UI screens to save
///   MSAA framebuffer VRAM and resolve cost, and restored during gameplay (`Countdown`/`Playing`/`Paused`).
pub fn apply_video_settings(
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Msaa, With<PlayerCamera>>,
    mut last_video: Local<Option<VideoCfg>>,
    mut last_msaa: Local<Option<Msaa>>,
) {
    let video_changed = last_video.as_ref() != Some(&settings.video);
    let in_3d = matches!(
        *state.get(),
        AppState::Countdown
            | AppState::Resuming
            | AppState::Playing
            | AppState::Paused
            | AppState::SensFinderPlaying
            | AppState::SensFinderPaused
    );
    let desired_msaa = if in_3d {
        settings.video.msaa.to_bevy_msaa()
    } else {
        Msaa::Off
    };
    let msaa_changed = *last_msaa != Some(desired_msaa);

    if !video_changed && !msaa_changed {
        return;
    }

    if video_changed && let Ok(mut window) = windows.single_mut() {
        let desired_present = bevy_present_mode(&settings.video);
        if window.present_mode != desired_present {
            window.present_mode = desired_present;
        }
        let desired_mode = bevy_window_mode(&settings.video);
        if window.mode != desired_mode {
            window.mode = desired_mode;
        }
        *last_video = Some(settings.video);
    }

    if msaa_changed {
        let mut applied = false;
        for mut msaa in &mut cameras {
            if *msaa != desired_msaa {
                *msaa = desired_msaa;
            }
            applied = true;
        }
        if applied {
            *last_msaa = Some(desired_msaa);
        }
    }
}

/// Enforces `settings.video.fps_cap` at the end of gameplay frames (`Last` schedule) using
/// deadline tracking plus a short hybrid sleep + spin-wait to prevent timer oversleep drift.
/// Static UI screens rely on reactive `WinitSettings` and bypass busy-spinning entirely;
/// animated UI backdrops with VSync disabled are gently paced to 60 FPS so menus stay cool.
pub fn limit_fps(
    state: Res<State<AppState>>,
    settings: Res<Settings>,
    mut next_deadline: Local<Option<Instant>>,
) {
    let in_gameplay = matches!(
        *state.get(),
        AppState::Countdown | AppState::Resuming | AppState::Playing | AppState::SensFinderPlaying
    );
    let menu_animated = !in_gameplay
        && !settings.video.vsync
        && (settings.appearance.background_style == BackgroundStyle::Animated
            || *state.get() == AppState::Appearance);

    let cap = if in_gameplay {
        settings.video.fps_cap
    } else if menu_animated {
        60
    } else {
        0
    };
    if cap == 0 {
        *next_deadline = None;
        return;
    }

    let frame_time = Duration::from_secs_f64(1.0 / cap as f64);
    let now = Instant::now();
    let deadline = match *next_deadline {
        Some(prev) if prev > now.checked_sub(frame_time).unwrap_or(now) => prev + frame_time,
        _ => now + frame_time,
    };

    #[cfg(target_os = "linux")]
    const SPIN_GUARD: Duration = Duration::from_micros(300);
    #[cfg(not(target_os = "linux"))]
    const SPIN_GUARD: Duration = Duration::from_micros(1_000);

    if let Some(remaining) = deadline.checked_duration_since(Instant::now())
        && remaining > SPIN_GUARD
    {
        std::thread::sleep(remaining - SPIN_GUARD);
    }
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }

    *next_deadline = Some(deadline);
}

fn is_wayland_session() -> bool {
    #[cfg(target_os = "linux")]
    {
        let forced_x11 = std::env::var("WINIT_UNIX_BACKEND")
            .is_ok_and(|val| val.eq_ignore_ascii_case("x11"));
        if forced_x11 {
            return false;
        }
        std::env::var_os("WAYLAND_DISPLAY").is_some_and(|val| !val.is_empty())
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}
