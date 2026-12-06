use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;
use bevy::render::view::DebandDither;
use bevy_egui::PrimaryEguiContext;

use crate::core::ads::AdsState;
use crate::core::config::Settings;
use crate::core::input::{PlayerLook, Shot};
use crate::core::settings::HeadhunterAdsState;

/// Eye position of the stationary player.
pub const PLAYER_POS: Vec3 = Vec3::new(0.0, 1.7, 0.0);

/// Marker for the single persistent player camera.
#[derive(Component)]
pub struct PlayerCamera;

#[derive(Component, Clone, Debug)]
pub struct CameraRecoil {
    pub kick: Vec3,
    pub timer: Timer,
}

impl Default for CameraRecoil {
    fn default() -> Self {
        let mut timer = Timer::from_seconds(0.2, TimerMode::Once);
        timer.set_elapsed(std::time::Duration::from_secs_f32(0.2));
        Self {
            kick: Vec3::ZERO,
            timer,
        }
    }
}

/// Spawns the one persistent camera at [`PLAYER_POS`], looking down -Z, with
/// `PrimaryEguiContext` attached immediately in `PreStartup` so fonts and UI
/// render on Frame 0.
pub fn spawn_player_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        PrimaryEguiContext,
        Projection::Perspective(PerspectiveProjection {
            near: 0.05,
            far: 500.0,
            ..default()
        }),
        Tonemapping::None,
        DebandDither::Disabled,
        // Starts Off in Menu to save MSAA VRAM; `apply_video_settings` enables configured MSAA in gameplay.
        Msaa::Off,
        Transform::from_translation(PLAYER_POS).looking_to(-Vec3::Z, Vec3::Y),
        PlayerCamera,
        CameraRecoil::default(),
    ));
}

/// Applies active recoil decay to camera rotation BEFORE hitscan so aim matches visuals.
pub fn sync_camera_recoil(
    time: Res<Time>,
    settings: Res<Settings>,
    ads: Res<AdsState>,
    mut headhunter: ResMut<HeadhunterAdsState>,
    look: Res<PlayerLook>,
    mut camera_query: Query<(&mut Transform, &mut CameraRecoil), With<PlayerCamera>>,
) {
    let Ok((mut transform, mut recoil)) = camera_query.single_mut() else {
        return;
    };

    let in_ads = ads.progress > 0.05 || ads.is_active;
    let recoil_on = settings.recoil_enabled;
    let shake_on = settings.camera_shake_enabled;

    if in_ads {
        recoil.timer.set_elapsed(std::time::Duration::from_secs_f32(0.2));
        recoil.kick = Vec3::ZERO;

        let decay = (10.0 * time.delta_secs()).min(1.0);
        headhunter.current_recoil_pitch *= 1.0 - decay;
        headhunter.current_recoil_yaw *= 1.0 - decay;

        let (yaw_offset, pitch_offset) = if recoil_on && shake_on {
            (
                headhunter.current_recoil_yaw.to_degrees(),
                headhunter.current_recoil_pitch.to_degrees(),
            )
        } else {
            (0.0, 0.0)
        };

        let clamped_pitch = (look.pitch + pitch_offset).clamp(-89.0, 89.0);
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            (look.yaw + yaw_offset).to_radians(),
            clamped_pitch.to_radians(),
            0.0,
        );
    } else if !recoil.timer.is_finished() {
        recoil.timer.tick(time.delta());
        let factor = 1.0 - recoil.timer.fraction();
        let base_rot = Quat::from_euler(
            EulerRot::YXZ,
            look.yaw.to_radians(),
            look.pitch.to_radians(),
            0.0,
        );
        let recoil_rot = if recoil_on && shake_on {
            Quat::from_rotation_x(recoil.kick.x * factor)
        } else {
            Quat::IDENTITY
        };
        transform.rotation = base_rot * recoil_rot;
    }
}

/// Applies fresh recoil kick AFTER hitscan evaluates the shot, so the fired shot
/// lands accurately at the crosshair while recoil kicks visibly on the rendered frame.
#[allow(clippy::too_many_arguments)]
pub fn trigger_recoil(
    time: Res<Time>,
    settings: Res<Settings>,
    ads: Res<AdsState>,
    mut headhunter: ResMut<HeadhunterAdsState>,
    look: Res<PlayerLook>,
    mut shots: MessageReader<Shot>,
    mut camera_query: Query<(&mut Transform, &mut CameraRecoil), With<PlayerCamera>>,
) {
    let mut has_shot = false;
    for _ in shots.read() {
        has_shot = true;
    }
    if !has_shot {
        return;
    }

    let recoil_on = settings.recoil_enabled;
    let shake_on = settings.camera_shake_enabled;
    if !recoil_on || !shake_on {
        return;
    }

    let Ok((mut transform, mut recoil)) = camera_query.single_mut() else {
        return;
    };

    let in_ads = ads.progress > 0.05 || ads.is_active;
    if in_ads {
        headhunter.current_recoil_pitch = (headhunter.current_recoil_pitch + 0.042).min(0.14);
        let jitter = if ((time.elapsed_secs_wrapped() * 1000.0) as u32).is_multiple_of(2) {
            0.005
        } else {
            -0.005
        };
        headhunter.current_recoil_yaw = (headhunter.current_recoil_yaw + jitter).clamp(-0.02, 0.02);

        let clamped_pitch = (look.pitch + headhunter.current_recoil_pitch.to_degrees()).clamp(-89.0, 89.0);
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            (look.yaw + headhunter.current_recoil_yaw.to_degrees()).to_radians(),
            clamped_pitch.to_radians(),
            0.0,
        );
    } else {
        recoil.kick = Vec3::new(1.8f32.to_radians(), 0.0, 0.0);
        recoil.timer.reset();
        let base_rot = Quat::from_euler(
            EulerRot::YXZ,
            look.yaw.to_radians(),
            look.pitch.to_radians(),
            0.0,
        );
        transform.rotation = base_rot * Quat::from_rotation_x(recoil.kick.x);
    }
}
