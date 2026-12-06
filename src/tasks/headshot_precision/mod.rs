//! Headshot (Precision): adaptive headshot-only precision flicking on the empty Default arena.
//! - Uses the same standing capsule-bot target as Peek Defense (Y = 0.0, head at Y = 1.53m)
//! - Only the Head hitbox counts for points; body shots and air shots count as misses
//! - Adaptive distance progression: starts close (7.5m) and pushes further away on each headshot
//!   up to 28.0m, pulling back closer on missed shots

use bevy::prelude::*;

use crate::core::camera::{PLAYER_POS, PlayerCamera};
use crate::core::hit::{GameplaySet, Miss, TargetHit};
use crate::core::hit_zone::HitZone;
use crate::core::input::PlayerLook;
use crate::core::score::RoundScore;
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, ScoringMode, TaskInfo, task_playing, task_selected};
use crate::props::particles::spawn_pop_burst;
use crate::props::targets::{
    CAPSULE_HEAD_Y, TargetMaterial, TargetMeshes, spawn_headshot_capsule_target,
};

pub const INFO: TaskInfo = TaskInfo {
    id: "headshot_precision",
    name: "Headshot (Precision)",
    description: "Headshot-only precision flicks; bot moves further on headshots and closer on misses",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: true,
    auto_despawn_hitboxes: false,
};

// Angularly matched to the original 15m plane (±6.5m span, 1.6..8.2m flick steps).
const X_SPAN_RATIO: f32 = 6.5 / 15.0;
const MIN_STEP_RATIO: f32 = 1.6 / 15.0;
const MAX_STEP_RATIO: f32 = 8.2 / 15.0;

// Distance progression (matches the original ~4x angular precision ramp with 0.16m head radius).
const START_DISTANCE: f32 = 7.5;
const MIN_DISTANCE: f32 = 6.5;
const MAX_DISTANCE: f32 = 28.0;
const PUSH_ON_HIT: f32 = 1.16;
const PULL_ON_MISS: f32 = 0.87;

#[derive(Component)]
struct HeadshotPrecisionEntity;

#[derive(Component)]
struct HeadshotPrecisionTarget;

#[derive(Resource)]
struct HeadshotPrecisionState {
    current_distance: f32,
}

impl Default for HeadshotPrecisionState {
    fn default() -> Self {
        Self {
            current_distance: START_DISTANCE,
        }
    }
}

#[derive(Resource)]
struct HeadshotPrecisionRng(u64);

impl Default for HeadshotPrecisionRng {
    fn default() -> Self {
        Self(0x4EA0_5071_C3B9_28D7)
    }
}

impl HeadshotPrecisionRng {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn gen_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u32 << 24) as f32
    }

    fn gen_range(&mut self, min: f32, max: f32) -> f32 {
        min + self.gen_f32() * (max - min)
    }
}

pub fn plugin() -> impl Plugin {
    HeadshotPrecisionPlugin
}

struct HeadshotPrecisionPlugin;

impl Plugin for HeadshotPrecisionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HeadshotPrecisionState>()
            .init_resource::<HeadshotPrecisionRng>()
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                (handle_hits, handle_misses)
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

fn pick_next_x(rng: &mut HeadshotPrecisionRng, vacated_x: f32, old_dist: f32, new_dist: f32) -> f32 {
    let half_span = new_dist * X_SPAN_RATIO;
    let min_step = new_dist * MIN_STEP_RATIO;
    let max_step = new_dist * MAX_STEP_RATIO;
    // Project previous horizontal position onto the new distance plane so angular step stays consistent.
    let projected_prev = vacated_x * (new_dist / old_dist.max(1.0));

    let mut best_x = rng.gen_range(-half_span, half_span);
    let mut best_dist = -1.0f32;

    for _ in 0..48 {
        let cand = rng.gen_range(-half_span, half_span);
        let dist = (cand - projected_prev).abs();
        if (min_step..=max_step).contains(&dist) {
            return cand;
        }
        if dist > best_dist {
            best_dist = dist;
            best_x = cand;
        }
    }
    best_x
}

fn spawn_bot_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    x: f32,
    distance: f32,
) {
    let pos = Vec3::new(x, 0.0, -distance);
    let entity = spawn_headshot_capsule_target(commands, target_meshes, material.0.clone(), pos);
    commands
        .entity(entity)
        .insert((HeadshotPrecisionEntity, HeadshotPrecisionTarget));
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut state: ResMut<HeadshotPrecisionState>,
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
    existing: Query<Entity, With<HeadshotPrecisionEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    *state = HeadshotPrecisionState::default();
    *look = PlayerLook::default();
    if let Ok(mut cam_t) = cameras.single_mut() {
        cam_t.translation = PLAYER_POS;
        cam_t.rotation = Quat::IDENTITY;
    }

    spawn_bot_target(
        &mut commands,
        &target_meshes,
        &material,
        0.0,
        state.current_distance,
    );
}

#[allow(clippy::too_many_arguments)]
fn handle_hits(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut state: ResMut<HeadshotPrecisionState>,
    mut rng: ResMut<HeadshotPrecisionRng>,
    mut score: ResMut<RoundScore>,
    mut hits: MessageReader<TargetHit>,
    parents: Query<&ChildOf>,
    targets: Query<(Entity, &Transform), With<HeadshotPrecisionTarget>>,
) {
    for hit in hits.read() {
        if hit.hit_zone != Some(HitZone::Head) {
            continue;
        }
        let Ok(parent) = parents.get(hit.entity) else {
            continue;
        };
        let Ok((bot_entity, transform)) = targets.get(parent.parent()) else {
            continue;
        };

        let bot_pos = transform.translation;
        let head_pos = Vec3::new(bot_pos.x, bot_pos.y + CAPSULE_HEAD_Y, bot_pos.z);
        let velocities = std::array::from_fn::<_, 6, _>(|_| {
            Vec3::new(
                rng.gen_range(-1.8, 1.8),
                rng.gen_range(-1.0, 2.0),
                rng.gen_range(0.2, 1.8),
            )
        });
        spawn_pop_burst(
            &mut commands,
            &target_meshes,
            &material.0,
            head_pos,
            0.025,
            0.14,
            velocities,
        );
        commands.entity(bot_entity).despawn();

        score.points += 10;
        score.hits += 1;

        let old_dist = state.current_distance;
        let new_dist = (old_dist * PUSH_ON_HIT).min(MAX_DISTANCE);
        state.current_distance = new_dist;

        let next_x = pick_next_x(&mut rng, bot_pos.x, old_dist, new_dist);
        spawn_bot_target(&mut commands, &target_meshes, &material, next_x, new_dist);
    }
}

fn handle_misses(
    mut misses: MessageReader<Miss>,
    mut state: ResMut<HeadshotPrecisionState>,
    mut score: ResMut<RoundScore>,
    mut targets: Query<&mut Transform, With<HeadshotPrecisionTarget>>,
) {
    let old_dist = state.current_distance;
    let mut missed = false;
    for _ in misses.read() {
        score.points -= 3;
        score.misses += 1;
        state.current_distance = (state.current_distance * PULL_ON_MISS).max(MIN_DISTANCE);
        missed = true;
    }

    if !missed {
        return;
    }

    let new_dist = state.current_distance;
    let ratio = new_dist / old_dist.max(1.0);
    let half_span = new_dist * X_SPAN_RATIO;
    for mut transform in &mut targets {
        transform.translation.x = (transform.translation.x * ratio).clamp(-half_span, half_span);
        transform.translation.z = -new_dist;
    }
}

fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<HeadshotPrecisionEntity>>,
    mut state: ResMut<HeadshotPrecisionState>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    *state = HeadshotPrecisionState::default();
}
