//! Spidershot: one target at a time, alternating near/far spawns.
//! Follows the standard AimRust Default arena and target visual conventions.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::hit::{GameplaySet, TargetHit};
use crate::core::hit_zone::ReactionTimer;
use crate::core::input::PlayerLook;
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, ScoringMode, TaskInfo, task_playing, task_selected};
use crate::props::environment::{BackboardAssets, spawn_backboard_wall};
use crate::props::particles::spawn_pop_burst;
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};

pub const INFO: TaskInfo = TaskInfo {
    id: "spidershot",
    name: "Spidershot",
    description: "One target, alternating near and far",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: false,
    auto_despawn_hitboxes: true,
};

const RADIUS: f32 = 0.25;
const PLANE_Z: f32 = -15.0;
const CENTER: Vec2 = Vec2::new(0.0, 1.7);
const NEAR_MAX: f32 = 1.0;
const FAR_MIN: f32 = 3.0;
const FAR_MAX: f32 = 5.0;
const X_LIMIT: f32 = 6.0;
const Y_MIN: f32 = 0.5;
const Y_MAX: f32 = 4.5;

const WALL_WIDTH: f32 = 18.0;
const WALL_HEIGHT: f32 = 7.5;
const WALL_DEPTH: f32 = 0.3;
const WALL_Z: f32 = -15.6;

#[derive(Component)]
struct SpidershotEntity;

#[derive(Component)]
struct SpidershotTarget;

#[derive(Resource, Default)]
struct SpidershotState {
    index: u32,
}

#[derive(Resource)]
struct SpidershotRng(u64);

impl Default for SpidershotRng {
    fn default() -> Self {
        Self(0xD1B5_4A32_D192_ED03)
    }
}

impl SpidershotRng {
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
    SpidershotPlugin
}

struct SpidershotPlugin;

impl Plugin for SpidershotPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SpidershotRng>()
            .init_resource::<SpidershotState>()
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                respawn_on_hit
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

fn near_position(rng: &mut SpidershotRng) -> Vec3 {
    let angle = rng.gen_f32() * TAU;
    let radius = rng.gen_f32() * NEAR_MAX;
    Vec3::new(
        CENTER.x + angle.cos() * radius,
        CENTER.y + angle.sin() * radius,
        PLANE_Z,
    )
}

fn far_position(rng: &mut SpidershotRng) -> Vec3 {
    let angle = rng.gen_f32() * TAU;
    let radius = rng.gen_range(FAR_MIN, FAR_MAX);
    Vec3::new(
        (CENTER.x + angle.cos() * radius).clamp(-X_LIMIT, X_LIMIT),
        (CENTER.y + angle.sin() * radius).clamp(Y_MIN, Y_MAX),
        PLANE_Z,
    )
}

fn spawn_next(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    rng: &mut SpidershotRng,
    state: &mut SpidershotState,
) {
    state.index += 1;
    let position = if state.index % 2 == 1 {
        near_position(rng)
    } else {
        far_position(rng)
    };

    let entity = spawn_sphere(commands, target_meshes, material, position, RADIUS, None);
    commands.entity(entity).insert((
        SpidershotEntity,
        SpidershotTarget,
        ReactionTimer::new(),
    ));
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    backboard: Res<BackboardAssets>,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<SpidershotRng>,
    mut state: ResMut<SpidershotState>,
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
    existing: Query<Entity, With<SpidershotEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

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
    commands.entity(wall).insert(SpidershotEntity);
    commands.entity(shadow).insert(SpidershotEntity);

    state.index = 0;
    spawn_next(&mut commands, &target_meshes, &material, &mut rng, &mut state);
}

fn respawn_on_hit(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<SpidershotRng>,
    mut state: ResMut<SpidershotState>,
    mut hits: MessageReader<TargetHit>,
    targets: Query<(Entity, &Transform), With<SpidershotTarget>>,
) {
    for hit in hits.read() {
        let Ok((_, hit_transform)) = targets.get(hit.entity) else {
            continue;
        };
        let hit_pos = hit_transform.translation;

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
            hit_pos,
            0.03,
            0.14,
            velocities,
        );
        commands.entity(hit.entity).despawn();
        spawn_next(&mut commands, &target_meshes, &material, &mut rng, &mut state);
    }
}

fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<SpidershotEntity>>,
    mut state: ResMut<SpidershotState>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    state.index = 0;
}
