use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::config::{MapTimeOfDay, Settings};
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, SelectedTask, TaskRegistry, current_task_info};
use crate::props::environment::{RoomMaterials, spawn_room};
use crate::world::cylinder_arena::{CylinderArenaAssets, spawn_giant_cylinder_arena};
use crate::world::default_arena::{DefaultArenaAssets, spawn_default_arena};
use crate::world::default_arena_night::{DefaultNightArenaAssets, spawn_default_night_arena};
use crate::world::superflicks_arena::{SuperFlicksArenaAssets, spawn_superflicks_arena};
use crate::world::tenz_corridor_arena::{
    TenZArenaAssets, TenZIndicatorMaterials, spawn_tenz_corridor_arena,
};

/// Marks everything spawned as part of a round's arena (room + lights).
#[derive(Component)]
pub struct ArenaEntity;

/// Single-slot LRU arena asset cache: repeating the same scenario allocates 0 assets,
/// while switching to a different arena immediately drops the previous arena's GPU buffers.
enum CachedArenaAssets {
    Default(DefaultArenaAssets),
    DefaultNight(DefaultNightArenaAssets),
    Cylinder(CylinderArenaAssets),
    SuperFlicks(SuperFlicksArenaAssets),
    TenZ(TenZArenaAssets),
}

#[derive(Resource, Default)]
struct ArenaCache(Option<CachedArenaAssets>);

pub struct ArenaPlugin;

impl Plugin for ArenaPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ArenaCache>()
            .add_systems(OnEnter(AppState::Countdown), spawn_arena)
            .add_systems(
                OnEnter(AppState::SensFinderPlaying),
                spawn_sens_finder_arena,
            )
            .add_systems(OnEnter(AppState::Results), cleanup_arena)
            .add_systems(OnEnter(AppState::SensFinderSetup), cleanup_arena)
            .add_systems(OnEnter(AppState::SensFinderResults), cleanup_arena)
            .add_systems(OnEnter(AppState::Menu), cleanup_arena);
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_sens_finder_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
    mut cache: ResMut<ArenaCache>,
    settings: Res<Settings>,
    existing: Query<Entity, With<ArenaEntity>>,
) {
    if !existing.is_empty() {
        return;
    }
    if settings.map_time_of_day == MapTimeOfDay::Night {
        if !matches!(cache.0, Some(CachedArenaAssets::DefaultNight(_))) {
            cache.0 = Some(CachedArenaAssets::DefaultNight(
                DefaultNightArenaAssets::create(&mut meshes, &mut std_materials),
            ));
        }
        if let Some(CachedArenaAssets::DefaultNight(assets)) = cache.0.as_ref() {
            spawn_default_night_arena(&mut commands, assets);
        }
    } else {
        if !matches!(cache.0, Some(CachedArenaAssets::Default(_))) {
            cache.0 = Some(CachedArenaAssets::Default(DefaultArenaAssets::create(
                &mut meshes,
                &mut std_materials,
            )));
        }
        if let Some(CachedArenaAssets::Default(assets)) = cache.0.as_ref() {
            spawn_default_arena(&mut commands, assets);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn_arena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut std_materials: ResMut<Assets<StandardMaterial>>,
    mut cache: ResMut<ArenaCache>,
    room_materials: Res<RoomMaterials>,
    settings: Res<Settings>,
    registry: Res<TaskRegistry>,
    selected_task: Res<SelectedTask>,
    existing: Query<Entity, With<ArenaEntity>>,
    camera: Query<Entity, With<PlayerCamera>>,
) {
    // Always ensure a clean slate even if Countdown is entered directly.
    for entity in &existing {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<TenZIndicatorMaterials>();

    let arena = current_task_info(&registry, &selected_task)
        .map(|info| info.arena)
        .unwrap_or(ArenaKind::Room);

    match arena {
        ArenaKind::Cylinder => {
            if !matches!(cache.0, Some(CachedArenaAssets::Cylinder(_))) {
                cache.0 = Some(CachedArenaAssets::Cylinder(CylinderArenaAssets::create(
                    &mut meshes,
                    &mut std_materials,
                )));
            }
            if let Some(CachedArenaAssets::Cylinder(assets)) = cache.0.as_ref() {
                spawn_giant_cylinder_arena(&mut commands, assets);
            }
        }
        ArenaKind::SuperFlicks => {
            if !matches!(cache.0, Some(CachedArenaAssets::SuperFlicks(_))) {
                cache.0 = Some(CachedArenaAssets::SuperFlicks(
                    SuperFlicksArenaAssets::create(&mut meshes, &mut std_materials),
                ));
            }
            if let Some(CachedArenaAssets::SuperFlicks(assets)) = cache.0.as_ref() {
                spawn_superflicks_arena(&mut commands, assets);
            }
        }
        ArenaKind::TenZCorridor => {
            if !matches!(cache.0, Some(CachedArenaAssets::TenZ(_))) {
                cache.0 = Some(CachedArenaAssets::TenZ(TenZArenaAssets::create(
                    &mut meshes,
                    &mut std_materials,
                )));
            }
            if let Some(CachedArenaAssets::TenZ(assets)) = cache.0.as_ref() {
                spawn_tenz_corridor_arena(&mut commands, assets);
            }
        }
        ArenaKind::Default => {
            if settings.map_time_of_day == MapTimeOfDay::Night {
                if !matches!(cache.0, Some(CachedArenaAssets::DefaultNight(_))) {
                    cache.0 = Some(CachedArenaAssets::DefaultNight(
                        DefaultNightArenaAssets::create(&mut meshes, &mut std_materials),
                    ));
                }
                if let Some(CachedArenaAssets::DefaultNight(assets)) = cache.0.as_ref() {
                    spawn_default_night_arena(&mut commands, assets);
                }
            } else {
                if !matches!(cache.0, Some(CachedArenaAssets::Default(_))) {
                    cache.0 = Some(CachedArenaAssets::Default(DefaultArenaAssets::create(
                        &mut meshes,
                        &mut std_materials,
                    )));
                }
                if let Some(CachedArenaAssets::Default(assets)) = cache.0.as_ref() {
                    spawn_default_arena(&mut commands, assets);
                }
            }
        }
        ArenaKind::Room => {
            cache.0 = None;
            spawn_room(&mut commands, &room_materials);

            commands.spawn((
                DirectionalLight {
                    shadow_maps_enabled: false,
                    illuminance: light_consts::lux::AMBIENT_DAYLIGHT,
                    ..default()
                },
                Transform::from_xyz(0.0, 8.0, 5.0).looking_at(Vec3::new(0.0, 0.0, -15.0), Vec3::Y),
                ArenaEntity,
            ));
        }
    }

    let is_night_default =
        arena == ArenaKind::Default && settings.map_time_of_day == MapTimeOfDay::Night;
    if let Ok(camera) = camera.single() {
        let ambient = if is_night_default {
            AmbientLight {
                color: Color::srgb(0.68, 0.76, 0.94),
                brightness: 95.0,
                ..default()
            }
        } else {
            AmbientLight {
                color: Color::WHITE,
                brightness: 200.0,
                ..default()
            }
        };
        commands.entity(camera).insert(ambient);
    }
}

fn cleanup_arena(
    mut commands: Commands,
    entities: Query<Entity, With<ArenaEntity>>,
    camera: Query<Entity, With<PlayerCamera>>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    commands.remove_resource::<TenZIndicatorMaterials>();
    if let Ok(camera) = camera.single() {
        commands.entity(camera).remove::<AmbientLight>();
    }
}
