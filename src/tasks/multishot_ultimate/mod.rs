//! Multishot Ultimate flicking task:
//! Up to 5 active spheres growing and shrinking in front of a backboard wall
//! on the Default arena, following the user's Settings target configuration.

pub mod spawning;
pub mod types;

use bevy::prelude::*;

use crate::core::hit::{GameplaySet, Miss, Target, TargetHit, TargetShape};
use crate::core::hit_zone::ReactionTimer;
use crate::core::score::RoundScore;
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, ScoringMode, TaskInfo, task_playing, task_selected};
use crate::props::environment::{BackboardAssets, spawn_backboard_wall};
use crate::props::particles::spawn_pop_burst;
use crate::props::targets::{TargetMaterial, TargetMeshes};
use spawning::*;
use types::*;

pub const INFO: TaskInfo = TaskInfo {
    id: "multishot_ultimate",
    name: "Multishot Ultimate",
    description: "Rapid target switching against dynamic shrinking targets",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: true,
    auto_despawn_hitboxes: true,
};

pub fn plugin() -> impl Plugin {
    MultishotUltimatePlugin
}

struct MultishotUltimatePlugin;

impl Plugin for MultishotUltimatePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MultishotUltimateStats>()
            .init_resource::<UltimateRng>()
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                update_shrinking_targets
                    .before(GameplaySet::Hitscan)
                    .run_if(task_playing(INFO.id)),
            )
            .add_systems(
                Update,
                (handle_hits, handle_misses)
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
    mut stats: ResMut<MultishotUltimateStats>,
    mut rng: ResMut<UltimateRng>,
    existing: Query<Entity, With<MultishotUltimateEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    *stats = MultishotUltimateStats::default();

    let (wall, shadow) = spawn_backboard_wall(
        &mut commands,
        &backboard,
        WALL_WIDTH,
        WALL_HEIGHT,
        WALL_DEPTH,
        WALL_Z,
    );
    commands.entity(wall).insert(MultishotUltimateEntity);
    commands.entity(shadow).insert(MultishotUltimateEntity);

    let initial_pos = pick_separated_pos(&[], &mut rng);
    spawn_single_target(&mut commands, &target_meshes, &material, initial_pos, &mut rng);
}

#[allow(clippy::too_many_arguments)]
fn update_shrinking_targets(
    mut commands: Commands,
    time: Res<Time>,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut score: ResMut<RoundScore>,
    mut stats: ResMut<MultishotUltimateStats>,
    mut rng: ResMut<UltimateRng>,
    mut targets: Query<(Entity, &mut Transform, &mut Target, &mut MultishotTarget)>,
) {
    // Fixed stack buffer eliminates per-frame heap allocation.
    let mut remaining_positions = [Vec3::ZERO; ACTIVE_TARGET_COUNT];
    let mut remaining_count = 0usize;

    for (entity, mut transform, mut target, mut multishot) in &mut targets {
        multishot.lifetime.tick(time.delta());

        if multishot.lifetime.is_finished() {
            commands.entity(entity).despawn();
            score.points -= 3;
            stats.expired_targets += 1;
        } else {
            let frac = multishot.lifetime.fraction();
            let new_radius = if frac < GROWTH_PHASE_FRACTION {
                let t = frac / GROWTH_PHASE_FRACTION;
                let eased = 1.0 - (1.0 - t) * (1.0 - t);
                (SPAWN_RADIUS + (multishot.max_radius - SPAWN_RADIUS) * eased).max(SPAWN_RADIUS)
            } else {
                let t = (frac - GROWTH_PHASE_FRACTION) / (1.0 - GROWTH_PHASE_FRACTION);
                (multishot.max_radius * (1.0 - t)).max(MIN_CONTRACT_RADIUS)
            };
            multishot.current_radius = new_radius;

            transform.scale = Vec3::splat(new_radius);
            target.shape = TargetShape::Sphere { radius: new_radius };

            if remaining_count < ACTIVE_TARGET_COUNT {
                remaining_positions[remaining_count] = transform.translation;
            }
            remaining_count += 1;
        }
    }

    if remaining_count < ACTIVE_TARGET_COUNT {
        stats.spawn_timer.tick(time.delta());
        if stats.spawn_timer.is_finished() {
            let pos = pick_separated_pos(&remaining_positions[..remaining_count], &mut rng);
            spawn_single_target(&mut commands, &target_meshes, &material, pos, &mut rng);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_hits(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut hits: MessageReader<TargetHit>,
    mut score: ResMut<RoundScore>,
    mut stats: ResMut<MultishotUltimateStats>,
    mut rng: ResMut<UltimateRng>,
    targets: Query<(Entity, &Transform, &MultishotTarget, &ReactionTimer)>,
) {
    for hit in hits.read() {
        let Ok((entity, transform, multishot, reaction)) = targets.get(hit.entity) else {
            continue;
        };

        let size_ratio = (multishot.current_radius / multishot.max_radius).clamp(0.1, 1.0);
        let bonus = 0.8 + 0.7 * size_ratio;
        let points = (10.0 * bonus).round() as i32;

        score.points += points;
        score.hits += 1;
        stats.targets_destroyed += 1;
        stats.total_ttk_ms += reaction.elapsed_ms;

        let hit_pos = transform.translation;
        commands.entity(entity).despawn();

        let velocities = std::array::from_fn::<_, 8, _>(|_| {
            Vec3::new(
                rng.gen_range(-2.8, 2.8),
                rng.gen_range(-1.6, 3.2),
                rng.gen_range(-1.5, 2.8),
            )
        });
        spawn_pop_burst(
            &mut commands,
            &target_meshes,
            &material.0,
            hit_pos,
            0.035,
            0.18,
            velocities,
        );

        let mut existing_positions = [Vec3::ZERO; ACTIVE_TARGET_COUNT];
        let mut count = 0usize;
        for (t_ent, t_trans, _, _) in &targets {
            if t_ent != entity && count < ACTIVE_TARGET_COUNT {
                existing_positions[count] = t_trans.translation;
                count += 1;
            }
        }

        let new_pos = pick_separated_pos(&existing_positions[..count], &mut rng);
        spawn_single_target(&mut commands, &target_meshes, &material, new_pos, &mut rng);
    }
}

fn handle_misses(mut misses: MessageReader<Miss>, mut score: ResMut<RoundScore>) {
    for _ in misses.read() {
        score.points -= 2;
        score.misses += 1;
    }
}

fn cleanup(
    mut commands: Commands,
    query: Query<Entity, With<MultishotUltimateEntity>>,
    mut stats: ResMut<MultishotUltimateStats>,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
    *stats = MultishotUltimateStats::default();
}
