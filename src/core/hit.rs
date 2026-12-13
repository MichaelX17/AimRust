//! Target/hitscan API. Consumed by task modules from Task_10.
#![allow(dead_code)]

use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::config::Settings;
use crate::core::hit_zone::{HitZone, ReactionTimer, TargetHitbox};
use crate::core::input::Shot;
use crate::core::raycast::{live_world_translation, ray_aabb, ray_hit};
use crate::core::round::RoundTimer;
use crate::core::score::RoundScore;
use crate::core::state::AppState;
use crate::core::task_api::{self, SelectedTask, TaskRegistry, current_task_info};

#[derive(Clone, Copy, Debug)]
pub enum TargetShape {
    Sphere { radius: f32 },
    /// Axis-aligned box (no rotation).
    Box { half_extents: Vec3 },
}

#[derive(Component)]
pub struct Target {
    pub shape: TargetShape,
    pub lifetime: Option<f32>,
}

/// Marks a target that already emitted [`TargetExpired`].
#[derive(Component)]
pub struct Expired;

/// Axis-aligned wall collider that blocks hitscan raycasts.
#[derive(Component, Clone, Copy, Debug)]
pub struct CoverWall {
    pub half_extents: Vec3,
}

#[derive(Message)]
pub struct TargetHit {
    pub entity: Entity,
    pub hit_zone: Option<HitZone>,
    pub reaction_ms: Option<f32>,
}

#[derive(Message)]
pub struct Miss;

#[derive(Message)]
pub struct TargetExpired {
    pub entity: Entity,
}

/// Target currently under the crosshair.
#[derive(Resource, Default)]
pub struct AimingAt(pub Option<Entity>);

/// Deterministic per-frame gameplay execution order during `AppState::Playing`.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum GameplaySet {
    Input,
    CameraSync,
    Hitscan,
    Scoring,
    Feedback,
    RoundTick,
}

fn in_hitscan_play(state: Res<State<AppState>>) -> bool {
    matches!(*state.get(), AppState::Playing | AppState::SensFinderPlaying)
}

pub struct HitPlugin;

impl Plugin for HitPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<TargetHit>()
            .add_message::<Miss>()
            .add_message::<TargetExpired>()
            .init_resource::<AimingAt>()
            .configure_sets(
                Update,
                (
                    GameplaySet::Input,
                    GameplaySet::CameraSync,
                    GameplaySet::Hitscan,
                    GameplaySet::Scoring,
                    GameplaySet::Feedback,
                    GameplaySet::RoundTick,
                )
                    .chain(),
            )
            .add_systems(OnExit(AppState::Playing), clear_aiming)
            .add_systems(OnExit(AppState::SensFinderPlaying), clear_aiming)
            .add_systems(
                Update,
                (
                    crate::core::hit_zone::tick_reaction_timers,
                    expire_targets,
                    update_aiming,
                    consume_shots,
                )
                    .chain()
                    .in_set(GameplaySet::Hitscan)
                    .run_if(in_hitscan_play),
            );
    }
}

fn clear_aiming(mut aiming: ResMut<AimingAt>) {
    aiming.0 = None;
}

/// Keeps [`AimingAt`] pointing at the nearest non-expired target under the crosshair.
fn update_aiming(
    camera: Query<&Transform, With<PlayerCamera>>,
    targets: Query<(Entity, &Target, &Transform), Without<Expired>>,
    walls: Query<(Entity, &CoverWall, &Transform)>,
    parents: Query<&ChildOf>,
    all_transforms: Query<&Transform>,
    mut aiming: ResMut<AimingAt>,
) {
    let Ok(camera) = camera.single() else {
        aiming.0 = None;
        return;
    };
    let origin = camera.translation;
    let dir = *camera.forward();
    if !origin.is_finite() || !dir.is_finite() {
        aiming.0 = None;
        return;
    }

    // Find nearest cover wall intersection to block targets behind cover
    let mut closest_wall_dist = f32::INFINITY;
    for (wall_entity, wall, transform) in &walls {
        let center = live_world_translation(wall_entity, transform, &parents, &all_transforms);
        if let Some(dist) = ray_aabb(origin, dir, center, wall.half_extents)
            && dist < closest_wall_dist
        {
            closest_wall_dist = dist;
        }
    }

    let mut best: Option<(f32, Entity)> = None;
    for (entity, target, transform) in &targets {
        let center = live_world_translation(entity, transform, &parents, &all_transforms);
        if let Some(distance) = ray_hit(origin, dir, center, &target.shape)
            && distance < closest_wall_dist
            && best.is_none_or(|(best_distance, _)| distance < best_distance)
        {
            best = Some((distance, entity));
        }
    }
    aiming.0 = best.map(|(_, entity)| entity);
}

/// Turns each shot into a hit or a miss based on the current aim.
#[allow(clippy::too_many_arguments)]
fn consume_shots(
    mut commands: Commands,
    mut shots: MessageReader<Shot>,
    mut aiming: ResMut<AimingAt>,
    mut hits: MessageWriter<TargetHit>,
    mut misses: MessageWriter<Miss>,
    hitboxes: Query<&TargetHitbox>,
    reaction_timers: Query<&ReactionTimer>,
    parents: Query<&ChildOf>,
    mut score: ResMut<RoundScore>,
    settings: Res<Settings>,
    registry: Res<TaskRegistry>,
    selected: Res<SelectedTask>,
    mut timer: ResMut<RoundTimer>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let auto_despawn_hitboxes =
        current_task_info(&registry, &selected).is_none_or(|info| info.auto_despawn_hitboxes);

    for _ in shots.read() {
        if let Some(entity) = aiming.0 {
            let hit_zone = hitboxes.get(entity).ok().map(|hb| hb.zone);
            let reaction_ms = reaction_timers
                .get(entity)
                .map(|rt| rt.elapsed_ms)
                .ok()
                .or_else(|| {
                    parents
                        .get(entity)
                        .ok()
                        .and_then(|parent| reaction_timers.get(parent.parent()).ok())
                        .map(|rt| rt.elapsed_ms)
                });

            if let Some(zone) = hit_zone
                && auto_despawn_hitboxes
            {
                task_api::on_target_hit(&mut score, zone, reaction_ms.unwrap_or(0.0));
            }

            hits.write(TargetHit {
                entity,
                hit_zone,
                reaction_ms,
            });

            if hit_zone.is_some() && auto_despawn_hitboxes {
                let root = parents
                    .get(entity)
                    .map(|p| p.parent())
                    .unwrap_or(entity);
                commands.entity(root).despawn();
                aiming.0 = None;
            }
        } else {
            misses.write(Miss);
            if settings.doa_mode_enabled {
                score.points = 0;
                timer.doa_failed = true;
                next_state.set(AppState::Results);
            }
        }
    }
}

/// Ticks target lifetimes; emits [`TargetExpired`] once per target.
fn expire_targets(
    time: Res<Time>,
    mut commands: Commands,
    mut targets: Query<(Entity, &mut Target, Has<Expired>)>,
    mut expired: MessageWriter<TargetExpired>,
) {
    for (entity, mut target, is_expired) in &mut targets {
        if is_expired {
            continue;
        }
        let Some(lifetime) = target.lifetime.as_mut() else {
            continue;
        };
        *lifetime -= time.delta_secs();
        if *lifetime <= 0.0 {
            commands.entity(entity).insert(Expired);
            expired.write(TargetExpired { entity });
        }
    }
}
