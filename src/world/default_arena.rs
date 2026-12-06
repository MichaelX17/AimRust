//! Default Open-Horizon aim-training environment (without center backboard wall):
//! - Expansive matte dark-charcoal ground plane (#222428) stretching infinitely to the horizon
//! - Single batched procedural grid mesh (1 draw call instead of 81 separate entities)
//! - Distinct, thicker, brighter white centerline along Z-axis (X = 0)
//! - Clean, cloudless gradient sky dome
//! - Bright, even outdoor directional & ambient lighting

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::core::arena::ArenaEntity;
use crate::world::open_horizon_arena::build_sky_gradient_mesh;

/// Builds a single merged flat quad mesh containing all floor grid lines (1 draw call).
pub(crate) fn build_floor_grid_mesh(
    x_min: i32,
    x_max: i32,
    z_min: i32,
    z_max: i32,
    line_width: f32,
    y: f32,
) -> Mesh {
    let half_w = line_width * 0.5;
    let x_start = x_min as f32;
    let x_end = x_max as f32;
    let z_start = z_min as f32;
    let z_end = z_max as f32;

    let count = ((z_max - z_min + 1) + (x_max - x_min)) as usize;
    let mut positions = Vec::with_capacity(count * 4);
    let mut normals = Vec::with_capacity(count * 4);
    let mut uvs = Vec::with_capacity(count * 4);
    let mut indices = Vec::with_capacity(count * 6);

    let mut push_quad = |x0: f32, z0: f32, x1: f32, z1: f32| {
        let base = positions.len() as u32;
        positions.extend_from_slice(&[[x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0]]);
        normals.extend_from_slice(&[[0.0, 1.0, 0.0]; 4]);
        uvs.extend_from_slice(&[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, 0.0]]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    };

    // Transverse lines (parallel to X-axis)
    for z in z_min..=z_max {
        let zf = z as f32;
        push_quad(x_start, zf - half_w, x_end, zf + half_w);
    }

    // Longitudinal lines (parallel to Z-axis, skipping center X = 0)
    for x in x_min..=x_max {
        if x == 0 {
            continue;
        }
        let xf = x as f32;
        push_quad(xf - half_w, z_start, xf + half_w, z_end);
    }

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

/// Cached GPU meshes and materials for the default Open-Horizon arena (built lazily once).
pub struct DefaultArenaAssets {
    floor_mesh: Handle<Mesh>,
    floor_mat: Handle<StandardMaterial>,
    grid_mesh: Handle<Mesh>,
    grid_line_mat: Handle<StandardMaterial>,
    center_line_mesh: Handle<Mesh>,
    center_line_mat: Handle<StandardMaterial>,
    sky_mesh: Handle<Mesh>,
    sky_mat: Handle<StandardMaterial>,
}

impl DefaultArenaAssets {
    pub fn create(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let floor_size = 400.0;
        Self {
            floor_mesh: meshes.add(render_only(Mesh::from(Plane3d::new(
                Vec3::Y,
                Vec2::splat(floor_size * 0.5),
            )))),
            floor_mat: materials.add(StandardMaterial {
                base_color: Color::srgb_u8(0x22, 0x24, 0x28),
                perceptual_roughness: 0.98,
                metallic: 0.0,
                reflectance: 0.05,
                ..default()
            }),
            grid_mesh: meshes.add(build_floor_grid_mesh(-20, 20, -30, 10, 0.035, 0.002)),
            grid_line_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.52, 0.55, 0.60),
                perceptual_roughness: 0.85,
                metallic: 0.0,
                ..default()
            }),
            center_line_mesh: meshes.add(render_only(Mesh::from(Plane3d::new(
                Vec3::Y,
                Vec2::new(0.04, 20.0),
            )))),
            center_line_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.96, 0.97, 1.0),
                perceptual_roughness: 0.5,
                metallic: 0.0,
                emissive: LinearRgba::rgb(0.3, 0.32, 0.35),
                ..default()
            }),
            sky_mesh: meshes.add(build_sky_gradient_mesh(
                350.0,
                32,
                12,
                [0.918, 0.910, 0.788, 1.0],
                [0.761, 0.875, 0.941, 1.0],
                [0.420, 0.576, 0.769, 1.0],
            )),
            sky_mat: materials.add(StandardMaterial {
                unlit: true,
                perceptual_roughness: 1.0,
                ..default()
            }),
        }
    }
}

/// Spawns the default Open-Horizon 3D aim-training environment using cached GPU handles.
pub fn spawn_default_arena(commands: &mut Commands, assets: &DefaultArenaAssets) {
    commands.spawn((
        Mesh3d(assets.floor_mesh.clone()),
        MeshMaterial3d(assets.floor_mat.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.grid_mesh.clone()),
        MeshMaterial3d(assets.grid_line_mat.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.center_line_mesh.clone()),
        MeshMaterial3d(assets.center_line_mat.clone()),
        Transform::from_xyz(0.0, 0.003, -10.0),
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.sky_mesh.clone()),
        MeshMaterial3d(assets.sky_mat.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: false,
            illuminance: 30_000.0,
            color: Color::srgb(0.99, 0.98, 0.96),
            ..default()
        },
        Transform::from_xyz(2.0, 16.0, 8.0).looking_at(Vec3::new(0.0, 2.5, -10.0), Vec3::Y),
        ArenaEntity,
    ));
}
