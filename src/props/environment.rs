use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::core::arena::ArenaEntity;
use crate::core::config::{MapTimeOfDay, Settings};

const BACKBOARD_DAY_RGB: [u8; 3] = [0xD6, 0xD9, 0xDE];
const BACKBOARD_NIGHT_RGB: [u8; 3] = [0x2B, 0x30, 0x3B];

fn backboard_rgb(time_of_day: MapTimeOfDay) -> [u8; 3] {
    match time_of_day {
        MapTimeOfDay::Day => BACKBOARD_DAY_RGB,
        MapTimeOfDay::Night => BACKBOARD_NIGHT_RGB,
    }
}

/// Shared materials and cached GPU-only meshes for the room shell.
#[derive(Resource)]
pub struct RoomMaterials {
    pub floor: Handle<StandardMaterial>,
    pub ceiling: Handle<StandardMaterial>,
    pub walls: Handle<StandardMaterial>,
    floor_mesh: Handle<Mesh>,
    walls_mesh: Handle<Mesh>,
}

/// Cached materials and unit meshes reused across all backboard-wall tasks (0 per-round allocs).
#[derive(Resource)]
pub struct BackboardAssets {
    pub backboard_mat: Handle<StandardMaterial>,
    pub shadow_mat: Handle<StandardMaterial>,
    pub unit_cuboid: Handle<Mesh>,
    pub unit_quad: Handle<Mesh>,
}

fn surface(rgb: [u8; 3]) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb_u8(rgb[0], rgb[1], rgb[2]),
        perceptual_roughness: 1.0,
        metallic: 0.0,
        unlit: true,
        ..default()
    }
}

/// Builds a single 4-quad inward-facing mesh for the room walls (8 tris, 1 draw call).
fn build_room_walls_mesh() -> Mesh {
    let mut positions = Vec::with_capacity(16);
    let mut normals = Vec::with_capacity(16);
    let mut uvs = Vec::with_capacity(16);
    let mut indices = Vec::with_capacity(24);

    let mut push_quad = |p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], n: [f32; 3]| {
        let base = positions.len() as u32;
        positions.extend_from_slice(&[p0, p1, p2, p3]);
        normals.extend_from_slice(&[n; 4]);
        uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    // Far wall at z = -30 (facing +Z)
    push_quad([-10.0, 0.0, -30.0], [10.0, 0.0, -30.0], [10.0, 6.0, -30.0], [-10.0, 6.0, -30.0], [0.0, 0.0, 1.0]);
    // Rear wall at z = 5 (facing -Z)
    push_quad([10.0, 0.0, 5.0], [-10.0, 0.0, 5.0], [-10.0, 6.0, 5.0], [10.0, 6.0, 5.0], [0.0, 0.0, -1.0]);
    // Left wall at x = -10 (facing +X)
    push_quad([-10.0, 0.0, 5.0], [-10.0, 0.0, -30.0], [-10.0, 6.0, -30.0], [-10.0, 6.0, 5.0], [1.0, 0.0, 0.0]);
    // Right wall at x = 10 (facing -X)
    push_quad([10.0, 0.0, -30.0], [10.0, 0.0, 5.0], [10.0, 6.0, 5.0], [10.0, 6.0, -30.0], [-1.0, 0.0, 0.0]);

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn render_only(mut mesh: Mesh) -> Mesh {
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh
}

/// Creates the shared room & backboard materials and cached meshes once at startup.
pub fn create_room_materials(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    settings: Option<Res<Settings>>,
) {
    let colors = settings
        .as_ref()
        .map(|settings| settings.colors)
        .unwrap_or_default();

    commands.insert_resource(RoomMaterials {
        floor: materials.add(surface(colors.floor)),
        ceiling: materials.add(surface(colors.ceiling)),
        walls: materials.add(surface(colors.walls)),
        floor_mesh: meshes.add(render_only(Mesh::from(Plane3d::new(
            Vec3::Y,
            Vec2::new(10.0, 17.5),
        )))),
        walls_mesh: meshes.add(build_room_walls_mesh()),
    });

    let time_of_day = settings
        .as_ref()
        .map(|s| s.map_time_of_day)
        .unwrap_or_default();
    let [br, bg, bb] = backboard_rgb(time_of_day);

    commands.insert_resource(BackboardAssets {
        backboard_mat: materials.add(StandardMaterial {
            base_color: Color::srgb_u8(br, bg, bb),
            perceptual_roughness: 0.92,
            metallic: 0.01,
            reflectance: 0.2,
            ..default()
        }),
        shadow_mat: materials.add(StandardMaterial {
            base_color: Color::srgba_u8(0x0a, 0x0c, 0x0f, 0x99),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        unit_cuboid: meshes.add(render_only(Mesh::from(Cuboid::new(1.0, 1.0, 1.0)))),
        unit_quad: meshes.add(render_only(Mesh::from(Plane3d::new(
            Vec3::Y,
            Vec2::splat(0.5),
        )))),
    });
}

type RoomColorKey = ([u8; 3], [u8; 3], [u8; 3], MapTimeOfDay);

/// Recolors the shared room & backboard materials only when room colors or map lighting change.
pub fn update_room_materials(
    settings: Res<Settings>,
    room: Option<Res<RoomMaterials>>,
    backboard: Option<Res<BackboardAssets>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_colors: Local<Option<RoomColorKey>>,
) {
    if !settings.is_changed() {
        return;
    }
    let next = (
        settings.colors.floor,
        settings.colors.ceiling,
        settings.colors.walls,
        settings.map_time_of_day,
    );
    if *last_colors == Some(next) {
        return;
    }
    *last_colors = Some(next);

    if let Some(room) = room {
        set_color(&mut materials, &room.floor, next.0);
        set_color(&mut materials, &room.ceiling, next.1);
        set_color(&mut materials, &room.walls, next.2);
    }
    if let Some(backboard) = backboard {
        set_color(&mut materials, &backboard.backboard_mat, backboard_rgb(next.3));
    }
}

fn set_color(
    materials: &mut Assets<StandardMaterial>,
    handle: &Handle<StandardMaterial>,
    rgb: [u8; 3],
) {
    if let Some(mut material) = materials.get_mut(handle) {
        material.base_color = Color::srgb_u8(rgb[0], rgb[1], rgb[2]);
    }
}

/// Spawns the room shell (floor, ceiling, and single batched 4-wall mesh) using cached handles.
///
/// Interior bounds: x -10..10, y 0..6, z -30..5.
pub fn spawn_room(commands: &mut Commands, materials: &RoomMaterials) {
    // Floor (y = 0, facing +Y)
    commands.spawn((
        Mesh3d(materials.floor_mesh.clone()),
        MeshMaterial3d(materials.floor.clone()),
        Transform::from_xyz(0.0, 0.0, -12.5),
        ArenaEntity,
    ));
    // Ceiling (y = 6, flipped to face -Y)
    commands.spawn((
        Mesh3d(materials.floor_mesh.clone()),
        MeshMaterial3d(materials.ceiling.clone()),
        Transform::from_xyz(0.0, 6.0, -12.5)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
        ArenaEntity,
    ));
    // All 4 interior walls in 1 draw call
    commands.spawn((
        Mesh3d(materials.walls_mesh.clone()),
        MeshMaterial3d(materials.walls.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
}

/// Spawns a standard matte concrete/plaster backboard wall with a subtle 2-tri unlit floor
/// contact shadow quad using cached handles (zero per-round asset allocations).
pub fn spawn_backboard_wall(
    commands: &mut Commands,
    backboard: &BackboardAssets,
    width: f32,
    height: f32,
    depth: f32,
    wall_z: f32,
) -> (Entity, Entity) {
    let wall = commands
        .spawn((
            Mesh3d(backboard.unit_cuboid.clone()),
            MeshMaterial3d(backboard.backboard_mat.clone()),
            Transform::from_xyz(0.0, height * 0.5, wall_z)
                .with_scale(Vec3::new(width, height, depth)),
        ))
        .id();

    let shadow = commands
        .spawn((
            Mesh3d(backboard.unit_quad.clone()),
            MeshMaterial3d(backboard.shadow_mat.clone()),
            Transform::from_xyz(0.0, 0.0025, wall_z)
                .with_scale(Vec3::new(width + 0.4, 1.0, 0.4)),
        ))
        .id();

    (wall, shadow)
}
