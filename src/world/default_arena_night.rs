//! Night variant of the Default Open-Horizon aim-training environment:
//! - Same layout & geometry as the Day default arena, tuned for low-glare night sessions
//! - Deep matte obsidian ground plane (#10131A) with calm slate grid and moonlit centerline
//! - Deep midnight-indigo gradient sky dome with subtle high-altitude starfield & soft moon
//! - Balanced cool moonlight directional illumination so targets pop with 3D depth without glare

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::core::arena::ArenaEntity;
use crate::world::default_arena::build_floor_grid_mesh;
use crate::world::open_horizon_arena::build_sky_gradient_mesh;

fn render_only(mut mesh: Mesh) -> Mesh {
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh
}

/// Builds a single batched starfield mesh of tiny subtle quads high above the horizon
/// (`elevation > 16°`) so stars never compete with targets near eye level (1 draw call).
fn build_starfield_mesh(radius: f32, count: usize) -> Mesh {
    let mut positions = Vec::with_capacity(count * 4);
    let mut normals = Vec::with_capacity(count * 4);
    let mut colors = Vec::with_capacity(count * 4);
    let mut indices = Vec::with_capacity(count * 6);

    let mut seed: u64 = 0x57A8_F1E1_D901_4C2B;
    let mut next_f32 = || -> f32 {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 40) as f32 / (1u32 << 24) as f32
    };

    for _ in 0..count {
        let theta = next_f32() * std::f32::consts::TAU;
        // Keep stars well above the horizon (0.28..1.42 rad => ~16°..81°) away from target lanes
        let phi = 0.28 + next_f32().powf(0.85) * 1.14;
        let (sin_p, cos_p) = phi.sin_cos();
        let (sin_t, cos_t) = theta.sin_cos();

        let dir = Vec3::new(cos_p * sin_t, sin_p, cos_p * cos_t).normalize();
        let center = dir * radius;
        let inward = -dir;
        let tangent = inward.cross(Vec3::Y).normalize_or(Vec3::X);
        let bitangent = inward.cross(tangent).normalize();

        let half = 0.28 + next_f32() * 0.42;
        let brightness = 0.14 + next_f32() * 0.34;
        let tint_b = brightness * (1.0 + next_f32() * 0.18);
        let tint_r = brightness * (0.85 + next_f32() * 0.15);
        let col = [tint_r, brightness, tint_b, 1.0];

        let base = positions.len() as u32;
        let p0 = center - tangent * half - bitangent * half;
        let p1 = center + tangent * half - bitangent * half;
        let p2 = center + tangent * half + bitangent * half;
        let p3 = center - tangent * half + bitangent * half;

        positions.extend_from_slice(&[p0.to_array(), p1.to_array(), p2.to_array(), p3.to_array()]);
        normals.extend_from_slice(&[inward.to_array(); 4]);
        colors.extend_from_slice(&[col; 4]);
        indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Cached GPU meshes and materials for the Night Open-Horizon arena (built lazily once).
pub struct DefaultNightArenaAssets {
    floor_mesh: Handle<Mesh>,
    floor_mat: Handle<StandardMaterial>,
    grid_mesh: Handle<Mesh>,
    grid_line_mat: Handle<StandardMaterial>,
    center_line_mesh: Handle<Mesh>,
    center_line_mat: Handle<StandardMaterial>,
    sky_mesh: Handle<Mesh>,
    sky_mat: Handle<StandardMaterial>,
    stars_mesh: Handle<Mesh>,
    stars_mat: Handle<StandardMaterial>,
    moon_mesh: Handle<Mesh>,
    moon_mat: Handle<StandardMaterial>,
}

impl DefaultNightArenaAssets {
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
                base_color: Color::srgb_u8(0x10, 0x13, 0x1A),
                perceptual_roughness: 0.99,
                metallic: 0.0,
                reflectance: 0.03,
                ..default()
            }),
            grid_mesh: meshes.add(build_floor_grid_mesh(-20, 20, -30, 10, 0.035, 0.002)),
            grid_line_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.20, 0.25, 0.34),
                perceptual_roughness: 0.90,
                metallic: 0.0,
                ..default()
            }),
            center_line_mesh: meshes.add(render_only(Mesh::from(Plane3d::new(
                Vec3::Y,
                Vec2::new(0.04, 20.0),
            )))),
            center_line_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.50, 0.62, 0.78),
                perceptual_roughness: 0.65,
                metallic: 0.0,
                emissive: LinearRgba::rgb(0.08, 0.12, 0.18),
                ..default()
            }),
            sky_mesh: meshes.add(build_sky_gradient_mesh(
                350.0,
                32,
                12,
                [0.032, 0.052, 0.105, 1.0],
                [0.012, 0.022, 0.054, 1.0],
                [0.004, 0.007, 0.020, 1.0],
            )),
            sky_mat: materials.add(StandardMaterial {
                unlit: true,
                perceptual_roughness: 1.0,
                ..default()
            }),
            stars_mesh: meshes.add(build_starfield_mesh(330.0, 220)),
            stars_mat: materials.add(StandardMaterial {
                base_color: Color::WHITE,
                unlit: true,
                ..default()
            }),
            moon_mesh: meshes.add(render_only(Sphere::new(7.5).mesh().uv(20, 12))),
            moon_mat: materials.add(StandardMaterial {
                base_color: Color::srgb(0.82, 0.88, 0.98),
                unlit: true,
                ..default()
            }),
        }
    }
}

/// Spawns the low-glare Night Open-Horizon 3D aim-training environment using cached GPU handles.
pub fn spawn_default_night_arena(commands: &mut Commands, assets: &DefaultNightArenaAssets) {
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
        Mesh3d(assets.stars_mesh.clone()),
        MeshMaterial3d(assets.stars_mat.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.moon_mesh.clone()),
        MeshMaterial3d(assets.moon_mat.clone()),
        Transform::from_xyz(145.0, 155.0, -230.0),
        ArenaEntity,
    ));
    // Cool moonlight key illumination: enough 3D target shading without washing out dark surfaces
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: false,
            illuminance: 6_500.0,
            color: Color::srgb(0.76, 0.84, 1.0),
            ..default()
        },
        Transform::from_xyz(6.0, 16.0, 8.0).looking_at(Vec3::new(0.0, 2.5, -10.0), Vec3::Y),
        ArenaEntity,
    ));
}
