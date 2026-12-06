//! Gridshot: 3x3 grid of cells, always exactly 3 sphere targets.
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
    id: "gridshot",
    name: "Gridshot",
    description: "3 targets on a 3x3 grid; hit to respawn",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: false,
    auto_despawn_hitboxes: true,
};

const CELLS: usize = 9;
const SPACING: f32 = 1.3;
const CENTER_Y: f32 = 1.7;
const GRID_Z: f32 = -12.0;
const RADIUS: f32 = 0.32;
const TARGET_COUNT: usize = 3;

const WALL_WIDTH: f32 = 16.0;
const WALL_HEIGHT: f32 = 7.0;
const WALL_DEPTH: f32 = 0.3;
const WALL_Z: f32 = -12.6;

#[derive(Component)]
struct GridshotEntity;

#[derive(Component)]
struct GridCell(usize);

#[derive(Resource)]
struct GridshotRng(u64);

impl Default for GridshotRng {
    fn default() -> Self {
        Self(0x2545_F491_4F6C_DD1D)
    }
}

impl GridshotRng {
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
    GridshotPlugin
}

struct GridshotPlugin;

impl Plugin for GridshotPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GridshotRng>()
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

fn cell_position(cell: usize) -> Vec3 {
    let col = (cell % 3) as f32;
    let row = (cell / 3) as f32;
    Vec3::new(
        (col - 1.0) * SPACING,
        CENTER_Y + (1.0 - row) * SPACING,
        GRID_Z,
    )
}

fn spawn_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    cell: usize,
) {
    let entity = spawn_sphere(
        commands,
        target_meshes,
        material,
        cell_position(cell),
        RADIUS,
        None,
    );
    commands.entity(entity).insert((GridshotEntity, GridCell(cell)));
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    backboard: Res<BackboardAssets>,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<GridshotRng>,
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
    existing: Query<Entity, With<GridshotEntity>>,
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
    commands.entity(wall).insert(GridshotEntity);
    commands.entity(shadow).insert(GridshotEntity);

    let mut occupied = [false; CELLS];
    for _ in 0..TARGET_COUNT {
        let mut free = [0usize; CELLS];
        let mut count = 0;
        for (cell, &used) in occupied.iter().enumerate() {
            if !used {
                free[count] = cell;
                count += 1;
            }
        }
        if count == 0 {
            break;
        }
        let cell = free[(rng.next_u64() % count as u64) as usize];
        occupied[cell] = true;
        spawn_target(&mut commands, &target_meshes, &material, cell);
    }
}

fn respawn_on_hit(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<GridshotRng>,
    mut hits: MessageReader<TargetHit>,
    mut targets: Query<(Entity, &mut Transform, &mut GridCell), With<GridshotEntity>>,
) {
    for hit in hits.read() {
        let Ok((_, hit_transform, hit_cell)) = targets.get(hit.entity) else {
            continue;
        };
        let hit_pos = hit_transform.translation;
        let vacated = hit_cell.0;

        let velocities = std::array::from_fn::<_, 6, _>(|_| {
            Vec3::new(
                rng.gen_range(-2.0, 2.0),
                rng.gen_range(-1.2, 2.2),
                rng.gen_range(0.2, 2.0),
            )
        });
        spawn_pop_burst(
            &mut commands,
            &target_meshes,
            &material.0,
            hit_pos,
            0.035,
            0.14,
            velocities,
        );

        let mut occupied = [false; CELLS];
        for (entity, _, cell) in &targets {
            if entity != hit.entity {
                occupied[cell.0] = true;
            }
        }
        let mut free = [0usize; CELLS];
        let mut count = 0;
        for (cell, &used) in occupied.iter().enumerate() {
            if !used && cell != vacated {
                free[count] = cell;
                count += 1;
            }
        }
        if count == 0 {
            continue;
        }
        let cell = free[(rng.next_u64() % count as u64) as usize];

        if let Ok((_, mut transform, mut grid_cell)) = targets.get_mut(hit.entity) {
            transform.translation = cell_position(cell);
            grid_cell.0 = cell;
        }
    }
}

fn cleanup(mut commands: Commands, entities: Query<Entity, With<GridshotEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
