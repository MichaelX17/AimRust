//! 3D target controllers for the three Adaptive Sensitivity Finder drills:
//! Flicking, Tracking, and Micro-Adjustments.

use bevy::prelude::*;

use crate::core::camera::PLAYER_POS;
use crate::core::hit::TargetHit;
use crate::core::sens_finder::optimizer::DrillKind;
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};

/// Marker component for targets owned by the Adaptive Sensitivity Finder.
#[derive(Component)]
pub struct SensFinderTarget;

/// Deterministic motion controller for the Tracking drill target.
#[derive(Component)]
pub struct TrackingMotion {
    pub elapsed: f32,
    pub phase_x: f32,
    pub phase_y: f32,
    pub dir_timer: f32,
    pub dir_sign: f32,
    pub current_x: f32,
    pub rng_state: u64,
}

/// Per-trial target spawner state.
#[derive(Resource, Clone, Debug, Default)]
pub struct DrillController {
    pub drill: Option<DrillKind>,
    pub rng_state: u64,
    /// Alternates center-return vs. wide flicks so every trial has balanced distance.
    pub flick_step: u32,
    /// Anchor position for tight micro-adjustment clusters.
    pub micro_anchor: Vec2,
    pub micro_step: u32,
}

const TARGET_Z: f32 = -12.0;
const FLICK_RADIUS: f32 = 0.42;
const TRACK_RADIUS: f32 = 0.46;
const MICRO_RADIUS: f32 = 0.20;

impl DrillController {
    pub fn reset(&mut self, drill: DrillKind, seed: u64) {
        self.drill = Some(drill);
        self.rng_state = seed.max(1);
        self.flick_step = 0;
        self.micro_anchor = Vec2::new(0.0, PLAYER_POS.y + 0.15);
        self.micro_step = 0;
    }

    fn next_f32(&mut self) -> f32 {
        self.rng_state = self
            .rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.rng_state >> 40) as f32) / ((1u32 << 24) as f32)
    }

    fn next_range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.next_f32()
    }

    pub fn next_flick_pos(&mut self) -> Vec3 {
        self.flick_step += 1;
        if self.flick_step.is_multiple_of(2) {
            // Center reset target so every flick starts from a clean neutral angle.
            return Vec3::new(0.0, PLAYER_POS.y + 0.15, TARGET_Z);
        }
        let side = if self.next_f32() < 0.5 { -1.0 } else { 1.0 };
        let yaw_deg = side * self.next_range(12.0, 32.0);
        let pitch_deg = self.next_range(-10.0, 12.0);
        wall_pos_from_angles(yaw_deg, pitch_deg)
    }

    pub fn next_micro_pos(&mut self) -> Vec3 {
        self.micro_step += 1;
        if self.micro_step.is_multiple_of(5) {
            // Gently shift cluster anchor every 5 targets.
            self.micro_anchor = Vec2::new(
                self.next_range(-2.2, 2.2),
                PLAYER_POS.y + self.next_range(-0.4, 0.7),
            );
        }
        let angle = self.next_range(0.0, std::f32::consts::TAU);
        let dist = self.next_range(0.65, 1.45);
        let x = (self.micro_anchor.x + angle.cos() * dist).clamp(-3.8, 3.8);
        let y = (self.micro_anchor.y + angle.sin() * dist).clamp(0.75, 3.0);
        Vec3::new(x, y, TARGET_Z)
    }
}

fn wall_pos_from_angles(yaw_deg: f32, pitch_deg: f32) -> Vec3 {
    let dist = -TARGET_Z;
    let x = (yaw_deg.to_radians().tan() * dist).clamp(-7.5, 7.5);
    let y = (PLAYER_POS.y + pitch_deg.to_radians().tan() * dist).clamp(0.6, 3.6);
    Vec3::new(x, y, TARGET_Z)
}

/// Despawns all active diagnostic targets.
pub fn despawn_drill_targets(
    commands: &mut Commands,
    existing: &Query<Entity, With<SensFinderTarget>>,
) {
    for entity in existing {
        commands.entity(entity).despawn();
    }
}

/// Spawns the initial target(s) for a newly started trial.
pub fn spawn_initial_target(
    commands: &mut Commands,
    meshes: &TargetMeshes,
    material: &TargetMaterial,
    ctrl: &mut DrillController,
) {
    match ctrl.drill {
        Some(DrillKind::Flick) => {
            let pos = Vec3::new(0.0, PLAYER_POS.y + 0.15, TARGET_Z);
            let e = spawn_sphere(commands, meshes, material, pos, FLICK_RADIUS, None);
            commands.entity(e).insert(SensFinderTarget);
        }
        Some(DrillKind::MicroAdjust) => {
            let pos = ctrl.next_micro_pos();
            let e = spawn_sphere(commands, meshes, material, pos, MICRO_RADIUS, None);
            commands.entity(e).insert(SensFinderTarget);
        }
        Some(DrillKind::Tracking) => {
            let pos = Vec3::new(0.0, PLAYER_POS.y + 0.2, TARGET_Z);
            let e = spawn_sphere(commands, meshes, material, pos, TRACK_RADIUS, None);
            let seed = ctrl.rng_state;
            commands.entity(e).insert((
                SensFinderTarget,
                TrackingMotion {
                    elapsed: 0.0,
                    phase_x: ctrl.next_range(0.0, std::f32::consts::TAU),
                    phase_y: ctrl.next_range(0.0, std::f32::consts::TAU),
                    dir_timer: 1.1,
                    dir_sign: if ctrl.next_f32() < 0.5 { -1.0 } else { 1.0 },
                    current_x: 0.0,
                    rng_state: seed.wrapping_add(7919),
                },
            ));
        }
        None => {}
    }
}

/// Respawns Flick / Micro-Adjustment targets immediately on hit.
pub fn handle_drill_hits(
    mut commands: Commands,
    meshes: Option<Res<TargetMeshes>>,
    material: Option<Res<TargetMaterial>>,
    mut ctrl: ResMut<DrillController>,
    targets: Query<Entity, With<SensFinderTarget>>,
    mut hits: MessageReader<TargetHit>,
) {
    let (Some(meshes), Some(material)) = (meshes, material) else {
        hits.clear();
        return;
    };
    let mut respawn_needed = false;
    for ev in hits.read() {
        if targets.get(ev.entity).is_ok()
            && matches!(ctrl.drill, Some(DrillKind::Flick | DrillKind::MicroAdjust))
        {
            commands.entity(ev.entity).despawn();
            respawn_needed = true;
        }
    }
    if !respawn_needed {
        return;
    }
    let (pos, radius) = match ctrl.drill {
        Some(DrillKind::Flick) => (ctrl.next_flick_pos(), FLICK_RADIUS),
        Some(DrillKind::MicroAdjust) => (ctrl.next_micro_pos(), MICRO_RADIUS),
        _ => return,
    };
    let e = spawn_sphere(&mut commands, &meshes, &material, pos, radius, None);
    commands.entity(e).insert(SensFinderTarget);
}

/// Smoothly moves the Tracking drill target with controlled, deterministic direction changes.
pub fn update_tracking_target(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut TrackingMotion), With<SensFinderTarget>>,
) {
    let dt = time.delta_secs().clamp(0.0, 0.05);
    for (mut transform, mut motion) in &mut query {
        motion.elapsed += dt;
        motion.dir_timer -= dt;
        if motion.dir_timer <= 0.0 {
            motion.rng_state = motion
                .rng_state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let r = ((motion.rng_state >> 40) as f32) / ((1u32 << 24) as f32);
            motion.dir_sign = -motion.dir_sign;
            motion.dir_timer = 0.85 + r * 1.15;
        }

        let speed_x = 3.2 + 0.8 * (motion.elapsed * 1.3 + motion.phase_x).sin();
        motion.current_x += motion.dir_sign * speed_x * dt;
        if motion.current_x > 4.6 {
            motion.current_x = 4.6;
            motion.dir_sign = -1.0;
        } else if motion.current_x < -4.6 {
            motion.current_x = -4.6;
            motion.dir_sign = 1.0;
        }

        let y = PLAYER_POS.y + 0.25 + 0.55 * (motion.elapsed * 1.1 + motion.phase_y).sin();
        transform.translation = Vec3::new(motion.current_x, y, TARGET_Z);
    }
}
