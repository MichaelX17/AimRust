//! Cylinder Micro-Adjustment aim task:
//! 24 small stationary targets distributed across the entire giant cylinder room with wide separation.
//! Targets remain stationary and only despawn when hit by the player.

pub mod types;

use bevy::prelude::*;

use crate::core::hit::{GameplaySet, TargetHit};
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, ScoringMode, TaskInfo, task_playing, task_selected};
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};
use types::*;

pub const INFO: TaskInfo = TaskInfo {
    id: "cylinder_micro",
    name: "Cylinder Micro",
    description: "Full-room high-verticality target micro-aiming on the giant cylinder",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Cylinder,
    is_sniper_mode: false,
    custom_scoring: false,
    auto_despawn_hitboxes: true,
};

pub fn plugin() -> impl Plugin {
    CylinderMicroPlugin
}

struct CylinderMicroPlugin;

impl Plugin for CylinderMicroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MicroRng>()
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                handle_hits
                    .in_set(GameplaySet::Scoring)
                    .run_if(task_playing(INFO.id)),
            )
            .add_systems(
                OnEnter(AppState::Results),
                cleanup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                OnEnter(AppState::Menu),
                cleanup.run_if(task_selected(INFO.id)),
            );
    }
}

fn polar_to_cartesian(yaw: f32, y: f32) -> Vec3 {
    Vec3::new(
        CYLINDER_TARGET_RADIUS * yaw.sin(),
        y,
        -CYLINDER_TARGET_RADIUS * yaw.cos(),
    )
}

fn sample_height(rng: &mut MicroRng) -> f32 {
    let roll = rng.gen_f32();
    if roll < 0.50 {
        rng.gen_range(1.5, 18.0)
    } else if roll < 0.85 {
        rng.gen_range(18.0, 45.0)
    } else {
        rng.gen_range(45.0, 85.0)
    }
}

fn pick_separated_position(existing_positions: &[Vec3], rng: &mut MicroRng) -> Vec3 {
    const MIN_SEP_SQ: f32 = MIN_TARGET_SEPARATION * MIN_TARGET_SEPARATION;
    let mut best_pos = Vec3::ZERO;
    let mut max_min_dist_sq = -1.0f32;

    for _ in 0..30 {
        let yaw = rng.gen_range(0.0, std::f32::consts::TAU);
        let y = sample_height(rng);
        let candidate = polar_to_cartesian(yaw, y);

        if existing_positions.is_empty() {
            return candidate;
        }

        let mut min_dist_sq = f32::INFINITY;
        for &existing in existing_positions {
            let d2 = candidate.distance_squared(existing);
            if d2 < min_dist_sq {
                min_dist_sq = d2;
                if min_dist_sq <= max_min_dist_sq {
                    break;
                }
            }
        }

        if min_dist_sq >= MIN_SEP_SQ {
            return candidate;
        }

        if min_dist_sq > max_min_dist_sq {
            max_min_dist_sq = min_dist_sq;
            best_pos = candidate;
        }
    }

    best_pos
}

fn spawn_single_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    pos: Vec3,
) -> Entity {
    let entity = spawn_sphere(commands, target_meshes, material, pos, TARGET_RADIUS, None);
    commands
        .entity(entity)
        .insert((MicroTarget, CylinderMicroEntity));
    entity
}

fn setup(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<MicroRng>,
    existing: Query<Entity, With<CylinderMicroEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let mut spawned_positions = [Vec3::ZERO; ACTIVE_TARGET_COUNT];
    for i in 0..ACTIVE_TARGET_COUNT {
        let pos = pick_separated_position(&spawned_positions[..i], &mut rng);
        spawned_positions[i] = pos;
        spawn_single_target(&mut commands, &target_meshes, &material, pos);
    }
}

fn handle_hits(
    mut hits: MessageReader<TargetHit>,
    mut rng: ResMut<MicroRng>,
    mut targets: Query<(Entity, &mut Transform), With<MicroTarget>>,
) {
    for hit in hits.read() {
        if targets.get(hit.entity).is_err() {
            continue;
        }

        let mut remaining_positions = [Vec3::ZERO; ACTIVE_TARGET_COUNT];
        let mut count = 0;
        for (t_ent, transform) in &targets {
            if t_ent != hit.entity && count < ACTIVE_TARGET_COUNT {
                remaining_positions[count] = transform.translation;
                count += 1;
            }
        }

        let pos = pick_separated_position(&remaining_positions[..count], &mut rng);
        if let Ok((_, mut transform)) = targets.get_mut(hit.entity) {
            transform.translation = pos;
        }
    }
}

fn cleanup(mut commands: Commands, query: Query<Entity, With<CylinderMicroEntity>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
