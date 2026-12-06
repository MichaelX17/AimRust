//! Sixshot: six sphere targets, always visible, respawn on hit.
//! Follows the standard AimRust Default arena and target visual conventions.

use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::hit::{GameplaySet, TargetHit};
use crate::core::input::PlayerLook;
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, ScoringMode, TaskInfo, task_playing, task_selected};
use crate::props::environment::{BackboardAssets, spawn_backboard_wall};
use crate::props::particles::spawn_pop_burst;
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};

pub const INFO: TaskInfo = TaskInfo {
    id: "sixshot",
    name: "Sixshot",
    description: "Six targets; hit one, another appears",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: false,
    auto_despawn_hitboxes: true,
};

const TARGET_COUNT: usize = 6;
const RADIUS: f32 = 0.20;
const PLANE_Z: f32 = -15.0;
const X_RANGE: f32 = 4.0;
const Y_MIN: f32 = 0.8;
const Y_RANGE: f32 = 3.0;
const MIN_DISTANCE: f32 = 1.0;
const MAX_ATTEMPTS: usize = 200;

const WALL_WIDTH: f32 = 14.0;
const WALL_HEIGHT: f32 = 6.5;
const WALL_DEPTH: f32 = 0.3;
const WALL_Z: f32 = -15.6;

#[derive(Component)]
struct SixshotEntity;

#[derive(Component)]
struct SixshotTarget;

#[derive(Resource)]
struct SixshotRng(u64);

impl Default for SixshotRng {
    fn default() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }
}

impl SixshotRng {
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
    SixshotPlugin
}

struct SixshotPlugin;

impl Plugin for SixshotPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SixshotRng>()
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

fn sample_position(rng: &mut SixshotRng) -> Vec3 {
    Vec3::new(
        rng.gen_range(-X_RANGE, X_RANGE),
        rng.gen_range(Y_MIN, Y_MIN + Y_RANGE),
        PLANE_Z,
    )
}

fn random_valid_position(rng: &mut SixshotRng, occupied: &[Vec3]) -> Vec3 {
    const MIN_DIST_SQ: f32 = MIN_DISTANCE * MIN_DISTANCE;
    let mut fallback = Vec3::ZERO;
    let mut fallback_min_sq = -1.0f32;

    for _ in 0..MAX_ATTEMPTS {
        let candidate = sample_position(rng);
        let mut min_dist_sq = f32::INFINITY;
        for &point in occupied {
            let d2 = candidate.distance_squared(point);
            if d2 < min_dist_sq {
                min_dist_sq = d2;
                if min_dist_sq <= fallback_min_sq {
                    break;
                }
            }
        }
        if min_dist_sq >= MIN_DIST_SQ {
            return candidate;
        }
        if min_dist_sq > fallback_min_sq {
            fallback_min_sq = min_dist_sq;
            fallback = candidate;
        }
    }
    fallback
}

fn spawn_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    position: Vec3,
) {
    let entity = spawn_sphere(commands, target_meshes, material, position, RADIUS, None);
    commands.entity(entity).insert((SixshotEntity, SixshotTarget));
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    backboard: Res<BackboardAssets>,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<SixshotRng>,
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
    existing: Query<Entity, With<SixshotEntity>>,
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
    commands.entity(wall).insert(SixshotEntity);
    commands.entity(shadow).insert(SixshotEntity);

    let mut occupied = [Vec3::ZERO; TARGET_COUNT];
    for i in 0..TARGET_COUNT {
        let position = random_valid_position(&mut rng, &occupied[..i]);
        occupied[i] = position;
        spawn_target(&mut commands, &target_meshes, &material, position);
    }
}

fn respawn_on_hit(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<SixshotRng>,
    mut hits: MessageReader<TargetHit>,
    mut targets: Query<(Entity, &mut Transform), With<SixshotTarget>>,
) {
    for hit in hits.read() {
        let Ok((_, vacated_transform)) = targets.get(hit.entity) else {
            continue;
        };
        let vacated = vacated_transform.translation;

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
            vacated,
            0.025,
            0.14,
            velocities,
        );

        let mut occupied = [Vec3::ZERO; TARGET_COUNT + 1];
        let mut count = 0;
        for (entity, transform) in &targets {
            if entity != hit.entity && count < TARGET_COUNT {
                occupied[count] = transform.translation;
                count += 1;
            }
        }
        occupied[count] = vacated;
        count += 1;

        let position = random_valid_position(&mut rng, &occupied[..count]);

        if let Ok((_, mut transform)) = targets.get_mut(hit.entity) {
            transform.translation = position;
        }
    }
}

fn cleanup(mut commands: Commands, entities: Query<Entity, With<SixshotEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
