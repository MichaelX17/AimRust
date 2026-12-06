//! Giant vertical cylinder arena implementation for high-verticality and 360-degree aim training.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::core::arena::ArenaEntity;

/// Procedural inward-facing cylinder wall mesh with correct interior winding,
/// inward normals, and clean tiled UVs.
pub fn build_inward_cylinder_mesh(radius: f32, height: f32, segments: u32) -> Mesh {
    let vert_count = ((segments + 1) * 2) as usize;
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    let mut positions = Vec::with_capacity(vert_count);
    let mut normals = Vec::with_capacity(vert_count);
    let mut uvs = Vec::with_capacity(vert_count);
    let mut indices = Vec::with_capacity((segments * 6) as usize);

    let seg_f = segments as f32;
    let circumference = radius * std::f32::consts::TAU;

    for y_idx in 0..=1 {
        let y = y_idx as f32 * height;
        let v = y_idx as f32 * (height / 10.0);
        for s in 0..=segments {
            let u = s as f32 / seg_f;
            let theta = u * std::f32::consts::TAU;
            let (sin_t, cos_t) = theta.sin_cos();

            positions.push([radius * cos_t, y, radius * sin_t]);
            normals.push([-cos_t, 0.0, -sin_t]);
            uvs.push([u * (circumference / 10.0), v]);
        }
    }

    let ring_stride = segments + 1;
    for s in 0..segments {
        let b0 = s;
        let b1 = s + 1;
        let t0 = b0 + ring_stride;
        let t1 = b1 + ring_stride;

        indices.extend_from_slice(&[b0, b1, t0, b1, t1, t0]);
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds all 11 elevation reference rings as a single batched inward-facing band mesh
/// (1,408 tris & 1 draw call vs ~16,896 tris & 11 draw calls for 11 Torus entities).
fn build_elevation_rings_mesh(radius: f32, height: f32, band_half_h: f32, segments: u32) -> Mesh {
    let ring_count = ((height / 10.0) as u32).saturating_sub(1);
    let vert_per_ring = ((segments + 1) * 2) as usize;
    let mut positions = Vec::with_capacity(vert_per_ring * ring_count as usize);
    let mut normals = Vec::with_capacity(vert_per_ring * ring_count as usize);
    let mut uvs = Vec::with_capacity(vert_per_ring * ring_count as usize);
    let mut indices = Vec::with_capacity((segments * 6 * ring_count) as usize);

    let seg_f = segments as f32;
    let stride = segments + 1;

    for ring_idx in 1..=ring_count {
        let y_center = ring_idx as f32 * 10.0;
        let base = positions.len() as u32;
        for (row, y) in [y_center - band_half_h, y_center + band_half_h]
            .into_iter()
            .enumerate()
        {
            for s in 0..=segments {
                let u = s as f32 / seg_f;
                let (sin_t, cos_t) = (u * std::f32::consts::TAU).sin_cos();
                positions.push([radius * cos_t, y, radius * sin_t]);
                normals.push([-cos_t, 0.0, -sin_t]);
                uvs.push([u, row as f32]);
            }
        }
        for s in 0..segments {
            let b0 = base + s;
            let b1 = b0 + 1;
            let t0 = b0 + stride;
            let t1 = b1 + stride;
            indices.extend_from_slice(&[b0, b1, t0, b1, t1, t0]);
        }
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Cached GPU meshes & materials for the giant cylinder arena (built lazily once).
pub struct CylinderArenaAssets {
    height: f32,
    wall_mesh: Handle<Mesh>,
    wall_mat: Handle<StandardMaterial>,
    circle_mesh: Handle<Mesh>,
    floor_mat: Handle<StandardMaterial>,
    ceiling_mat: Handle<StandardMaterial>,
    rings_mesh: Handle<Mesh>,
    ring_mat: Handle<StandardMaterial>,
}

impl CylinderArenaAssets {
    pub fn create(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let radius = 35.0f32;
        let height = 120.0f32;
        let segments = 64u32;

        let mut circle = Mesh::from(Circle::new(radius));
        circle.asset_usage = RenderAssetUsages::RENDER_WORLD;

        Self {
            height,
            wall_mesh: meshes.add(build_inward_cylinder_mesh(radius, height, segments)),
            wall_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.12, 0.13, 0.15),
                perceptual_roughness: 0.9,
                metallic: 0.05,
                ..default()
            }),
            circle_mesh: meshes.add(circle),
            floor_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.08, 0.09, 0.10),
                perceptual_roughness: 0.95,
                metallic: 0.0,
                ..default()
            }),
            ceiling_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.06, 0.07, 0.08),
                perceptual_roughness: 0.95,
                metallic: 0.0,
                ..default()
            }),
            rings_mesh: meshes.add(build_elevation_rings_mesh(
                radius - 0.05,
                height,
                0.045,
                segments,
            )),
            ring_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.24, 0.27, 0.32),
                perceptual_roughness: 0.6,
                metallic: 0.1,
                ..default()
            }),
        }
    }
}

/// Spawns the giant vertical cylinder arena reusing cached GPU handles.
pub fn spawn_giant_cylinder_arena(commands: &mut Commands, assets: &CylinderArenaAssets) {
    commands.spawn((
        Mesh3d(assets.wall_mesh.clone()),
        MeshMaterial3d(assets.wall_mat.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.circle_mesh.clone()),
        MeshMaterial3d(assets.floor_mat.clone()),
        Transform::from_xyz(0.0, 0.0, 0.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.circle_mesh.clone()),
        MeshMaterial3d(assets.ceiling_mat.clone()),
        Transform::from_xyz(0.0, assets.height, 0.0)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.rings_mesh.clone()),
        MeshMaterial3d(assets.ring_mat.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: false,
            illuminance: light_consts::lux::AMBIENT_DAYLIGHT,
            ..default()
        },
        Transform::from_xyz(0.0, 80.0, 0.0).looking_at(Vec3::new(0.0, 0.0, 0.0), Vec3::Z),
        ArenaEntity,
    ));
    commands.spawn((
        PointLight {
            shadow_maps_enabled: false,
            intensity: 800_000.0,
            range: 200.0,
            color: Color::srgb(0.95, 0.97, 1.0),
            ..default()
        },
        Transform::from_xyz(0.0, 60.0, 0.0),
        ArenaEntity,
    ));
}
