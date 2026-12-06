//! Micro Adjust precision task:
//! - Up to 2 active small spheres hovering just in front of a compact backboard
//! - Tight micro-adjustment clustering (~75% close clusters, ~25% wider wall repositions)
//! - Crisp ~0.20s respawn delay after each hit before the replacement target appears

pub mod spawning;
pub mod types;

use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::hit::{GameplaySet, Miss, TargetHit};
use crate::core::hit_zone::ReactionTimer;
use crate::core::input::PlayerLook;
use crate::core::score::RoundScore;
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, ScoringMode, TaskInfo, task_playing, task_selected};
use crate::props::environment::{BackboardAssets, spawn_backboard_wall};
use crate::props::particles::spawn_pop_burst;
use crate::props::targets::{TargetMaterial, TargetMeshes};
use spawning::*;
use types::*;

pub const INFO: TaskInfo = TaskInfo {
    id: "micro_adjust",
    name: "Micro Adjust",
    description: "High-precision micro-adjustments against small 3D targets",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: true,
    auto_despawn_hitboxes: true,
};

pub fn plugin() -> impl Plugin {
    MicroAdjustPlugin
}

struct MicroAdjustPlugin;

impl Plugin for MicroAdjustPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MicroAdjustStats>()
            .init_resource::<MicroAdjustRng>()
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                (handle_hits, process_pending_respawns, handle_misses)
                    .chain()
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

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    backboard: Res<BackboardAssets>,
    material: Res<TargetMaterial>,
    target_meshes: Res<TargetMeshes>,
    mut stats: ResMut<MicroAdjustStats>,
    mut rng: ResMut<MicroAdjustRng>,
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
    existing: Query<Entity, With<MicroAdjustEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    *stats = MicroAdjustStats::default();
    *look = PlayerLook::default();
    if let Ok(mut cam_t) = cameras.single_mut() {
        cam_t.translation = Vec3::new(0.0, 1.7, 0.0);
        cam_t.rotation = Quat::IDENTITY;
    }

    let (wall, shadow) = spawn_backboard_wall(
        &mut commands,
        &backboard,
        WALL_WIDTH,
        WALL_HEIGHT,
        WALL_DEPTH,
        WALL_Z,
    );
    commands.entity(wall).insert(MicroAdjustEntity);
    commands.entity(shadow).insert(MicroAdjustEntity);

    let mut coords_list = [Vec2::ZERO; ACTIVE_TARGET_COUNT];
    for i in 0..ACTIVE_TARGET_COUNT {
        let coords = pick_target_coords(&coords_list[..i], &mut rng);
        coords_list[i] = coords;
        spawn_single_target(&mut commands, &target_meshes, &material, coords);
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_hits(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut hits: MessageReader<TargetHit>,
    mut score: ResMut<RoundScore>,
    mut stats: ResMut<MicroAdjustStats>,
    mut rng: ResMut<MicroAdjustRng>,
    targets: Query<(Entity, &Transform, &ReactionTimer), With<MicroAdjustTarget>>,
) {
    for hit in hits.read() {
        let Ok((entity, transform, reaction)) = targets.get(hit.entity) else {
            continue;
        };

        let velocities = std::array::from_fn::<_, 6, _>(|_| {
            Vec3::new(
                rng.gen_range(-1.4, 1.4),
                rng.gen_range(-0.9, 1.6),
                rng.gen_range(0.2, 1.5),
            )
        });
        spawn_pop_burst(
            &mut commands,
            &target_meshes,
            &material.0,
            transform.translation,
            0.02,
            0.14,
            velocities,
        );
        commands.entity(entity).despawn();

        stats.streak += 1;
        let streak_bonus = stats.streak.saturating_sub(1).min(10) as i32;
        score.points += 10 + streak_bonus;
        score.hits += 1;
        stats.targets_destroyed += 1;
        stats.total_ttk_ms += reaction.elapsed_ms;

        stats
            .pending_respawns
            .push(Timer::from_seconds(RESPAWN_DELAY_SECS, TimerMode::Once));
    }
}

fn process_pending_respawns(
    mut commands: Commands,
    time: Res<Time>,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut stats: ResMut<MicroAdjustStats>,
    mut rng: ResMut<MicroAdjustRng>,
    targets: Query<&Transform, With<MicroAdjustTarget>>,
) {
    if stats.pending_respawns.is_empty() {
        return;
    }

    let mut ready_count = 0usize;
    for timer in &mut stats.pending_respawns {
        timer.tick(time.delta());
        if timer.is_finished() {
            ready_count += 1;
        }
    }
    stats.pending_respawns.retain(|t| !t.is_finished());

    if ready_count == 0 {
        return;
    }

    let mut existing_coords = [Vec2::ZERO; ACTIVE_TARGET_COUNT];
    let mut count = 0usize;
    for t in &targets {
        if count < ACTIVE_TARGET_COUNT {
            existing_coords[count] = Vec2::new(t.translation.x, t.translation.y);
            count += 1;
        }
    }

    for _ in 0..ready_count {
        if count >= ACTIVE_TARGET_COUNT {
            break;
        }
        let coords = pick_target_coords(&existing_coords[..count], &mut rng);
        existing_coords[count] = coords;
        count += 1;
        spawn_single_target(&mut commands, &target_meshes, &material, coords);
    }
}

fn handle_misses(
    mut misses: MessageReader<Miss>,
    mut score: ResMut<RoundScore>,
    mut stats: ResMut<MicroAdjustStats>,
) {
    for _ in misses.read() {
        stats.streak = 0;
        score.points = (score.points - 3).max(0);
        score.misses += 1;
    }
}

fn cleanup(
    mut commands: Commands,
    query: Query<Entity, With<MicroAdjustEntity>>,
    mut stats: ResMut<MicroAdjustStats>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
    *stats = MicroAdjustStats::default();
}
