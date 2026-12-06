//! VCT NA - TenZ dark neon cyber-corridor arena:
//! - Long enclosed matte obsidian-charcoal rectangular tunnel stretching down -Z
//! - Glowing crimson-rose neon perspective rails along all 4 longitudinal corners,
//!   far spawn portal rectangle, and near player defense threshold gate
//! - Procedural glowing crimson geometric X-chevron emblem centered on the far wall
//! - 3 diegetic 3D LED life indicator bars below the far emblem (green -> red on breach)
//! - Balanced corridor lighting for crisp target readability from Z = -33m to Z = 0m

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

use crate::core::arena::ArenaEntity;

pub const CORRIDOR_WIDTH: f32 = 9.0;
pub const CORRIDOR_HEIGHT: f32 = 4.6;
pub const CORRIDOR_Z_NEAR: f32 = 2.0;
pub const CORRIDOR_Z_FAR: f32 = -34.0;
pub const SPAWN_Z: f32 = -33.2;
pub const BREACH_Z: f32 = -0.35;

/// Diegetic 3D life indicator pip (`0..=2`, left to right) on the far wall.
#[derive(Component)]
pub struct TenZLifePip(pub usize);

/// Marks the near threshold gate bars so they can briefly flash bright crimson on breach.
#[derive(Component)]
pub struct TenZBreachGate;

/// Shared material handles for toggling the 3 life pips and flashing the breach gate.
#[derive(Resource, Clone)]
pub struct TenZIndicatorMaterials {
    pub alive: Handle<StandardMaterial>,
    pub breached: Handle<StandardMaterial>,
    pub gate_normal: Handle<StandardMaterial>,
    pub gate_flash: Handle<StandardMaterial>,
}

/// Cached batched GPU meshes and materials for the TenZ corridor arena (32 draw calls -> 7).
pub struct TenZArenaAssets {
    floor_mesh: Handle<Mesh>,
    floor_mat: Handle<StandardMaterial>,
    walls_mesh: Handle<Mesh>,
    wall_mat: Handle<StandardMaterial>,
    static_neon_mesh: Handle<Mesh>,
    neon_crimson: Handle<StandardMaterial>,
    gate_mesh: Handle<Mesh>,
    pip_mesh: Handle<Mesh>,
    indicators: TenZIndicatorMaterials,
}

#[derive(Default)]
struct BatchBuilder {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    indices: Vec<u32>,
}

impl BatchBuilder {
    fn push_quad(&mut self, p0: [f32; 3], p1: [f32; 3], p2: [f32; 3], p3: [f32; 3], n: [f32; 3]) {
        let base = self.positions.len() as u32;
        self.positions.extend_from_slice(&[p0, p1, p2, p3]);
        self.normals.extend_from_slice(&[n; 4]);
        self.uvs.extend_from_slice(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]);
        self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }

    fn push_box(&mut self, size: Vec3, transform: Transform) {
        let h = size * 0.5;
        let faces: [([Vec3; 4], Vec3); 6] = [
            ([Vec3::new(-h.x, -h.y, h.z), Vec3::new(h.x, -h.y, h.z), Vec3::new(h.x, h.y, h.z), Vec3::new(-h.x, h.y, h.z)], Vec3::Z),
            ([Vec3::new(h.x, -h.y, -h.z), Vec3::new(-h.x, -h.y, -h.z), Vec3::new(-h.x, h.y, -h.z), Vec3::new(h.x, h.y, -h.z)], -Vec3::Z),
            ([Vec3::new(h.x, -h.y, h.z), Vec3::new(h.x, -h.y, -h.z), Vec3::new(h.x, h.y, -h.z), Vec3::new(h.x, h.y, h.z)], Vec3::X),
            ([Vec3::new(-h.x, -h.y, -h.z), Vec3::new(-h.x, -h.y, h.z), Vec3::new(-h.x, h.y, h.z), Vec3::new(-h.x, h.y, -h.z)], -Vec3::X),
            ([Vec3::new(-h.x, h.y, h.z), Vec3::new(h.x, h.y, h.z), Vec3::new(h.x, h.y, -h.z), Vec3::new(-h.x, h.y, -h.z)], Vec3::Y),
            ([Vec3::new(-h.x, -h.y, -h.z), Vec3::new(h.x, -h.y, -h.z), Vec3::new(h.x, -h.y, h.z), Vec3::new(-h.x, -h.y, h.z)], -Vec3::Y),
        ];
        for (verts, n) in faces {
            let tn = (transform.rotation * n).to_array();
            self.push_quad(
                transform.transform_point(verts[0]).to_array(),
                transform.transform_point(verts[1]).to_array(),
                transform.transform_point(verts[2]).to_array(),
                transform.transform_point(verts[3]).to_array(),
                tn,
            );
        }
    }

    fn build(self) -> Mesh {
        let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, self.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs);
        mesh.insert_indices(Indices::U32(self.indices));
        mesh
    }
}

fn build_corridor_walls_mesh(half_w: f32) -> Mesh {
    let h = CORRIDOR_HEIGHT;
    let zf = CORRIDOR_Z_FAR;
    let zn = CORRIDOR_Z_NEAR;
    let mut b = BatchBuilder::default();
    // Ceiling (-Y), Left (+X), Right (-X), Far (+Z), Rear (-Z)
    b.push_quad([-half_w, h, zf], [half_w, h, zf], [half_w, h, zn], [-half_w, h, zn], [0.0, -1.0, 0.0]);
    b.push_quad([-half_w, 0.0, zn], [-half_w, 0.0, zf], [-half_w, h, zf], [-half_w, h, zn], [1.0, 0.0, 0.0]);
    b.push_quad([half_w, 0.0, zf], [half_w, 0.0, zn], [half_w, h, zn], [half_w, h, zf], [-1.0, 0.0, 0.0]);
    b.push_quad([-half_w, 0.0, zf], [half_w, 0.0, zf], [half_w, h, zf], [-half_w, h, zf], [0.0, 0.0, 1.0]);
    b.push_quad([half_w, 0.0, zn], [-half_w, 0.0, zn], [-half_w, h, zn], [half_w, h, zn], [0.0, 0.0, -1.0]);
    b.build()
}

fn build_static_neon_mesh(length: f32, z_center: f32, half_w: f32) -> Mesh {
    let mut b = BatchBuilder::default();
    // 4 longitudinal corner rails
    for (x, y) in [
        (-half_w + 0.05, 0.05),
        (half_w - 0.05, 0.05),
        (-half_w + 0.05, CORRIDOR_HEIGHT - 0.05),
        (half_w - 0.05, CORRIDOR_HEIGHT - 0.05),
    ] {
        b.push_box(Vec3::new(0.11, 0.11, length), Transform::from_xyz(x, y, z_center));
    }
    // 4 far portal frame bars
    let far_z = CORRIDOR_Z_FAR + 0.05;
    b.push_box(Vec3::new(CORRIDOR_WIDTH, 0.12, 0.10), Transform::from_xyz(0.0, 0.06, far_z));
    b.push_box(Vec3::new(CORRIDOR_WIDTH, 0.12, 0.10), Transform::from_xyz(0.0, CORRIDOR_HEIGHT - 0.06, far_z));
    b.push_box(Vec3::new(0.12, CORRIDOR_HEIGHT, 0.10), Transform::from_xyz(-half_w + 0.06, CORRIDOR_HEIGHT * 0.5, far_z));
    b.push_box(Vec3::new(0.12, CORRIDOR_HEIGHT, 0.10), Transform::from_xyz(half_w - 0.06, CORRIDOR_HEIGHT * 0.5, far_z));

    // 8 far-wall V-chevron / X emblem strokes
    let emblem_z = CORRIDOR_Z_FAR + 0.07;
    let cy = CORRIDOR_HEIGHT * 0.5 + 0.12;
    let diag = Vec3::new(1.35, 0.22, 0.06);
    let arm = Vec3::new(1.15, 0.24, 0.06);
    for (size, pos, rot_z) in [
        (diag, Vec3::new(-0.95, cy + 0.52, emblem_z), -0.78f32),
        (diag, Vec3::new(-0.95, cy - 0.52, emblem_z), 0.78),
        (diag, Vec3::new(0.95, cy + 0.52, emblem_z), 0.78),
        (diag, Vec3::new(0.95, cy - 0.52, emblem_z), -0.78),
        (arm, Vec3::new(-0.34, cy + 1.10, emblem_z), -0.78),
        (arm, Vec3::new(0.34, cy + 1.10, emblem_z), 0.78),
        (arm, Vec3::new(-0.34, cy - 1.10, emblem_z), 0.78),
        (arm, Vec3::new(0.34, cy - 1.10, emblem_z), -0.78),
    ] {
        b.push_box(size, Transform::from_translation(pos).with_rotation(Quat::from_rotation_z(rot_z)));
    }

    // 4 floor chevron bars
    for z in [-14.0f32, -16.2] {
        for (x, rot_y) in [(-0.55f32, -0.45f32), (0.55, 0.45)] {
            b.push_box(
                Vec3::new(1.6, 0.015, 0.12),
                Transform::from_xyz(x, 0.012, z).with_rotation(Quat::from_rotation_y(rot_y)),
            );
        }
    }
    b.build()
}

fn build_breach_gate_mesh(half_w: f32) -> Mesh {
    let mut b = BatchBuilder::default();
    b.push_box(
        Vec3::new(0.18, CORRIDOR_HEIGHT, 0.18),
        Transform::from_xyz(-half_w + 0.09, CORRIDOR_HEIGHT * 0.5, BREACH_Z),
    );
    b.push_box(
        Vec3::new(0.18, CORRIDOR_HEIGHT, 0.18),
        Transform::from_xyz(half_w - 0.09, CORRIDOR_HEIGHT * 0.5, BREACH_Z),
    );
    b.push_box(
        Vec3::new(CORRIDOR_WIDTH, 0.03, 0.14),
        Transform::from_xyz(0.0, 0.015, BREACH_Z),
    );
    b.build()
}

impl TenZArenaAssets {
    pub fn create(
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let length = CORRIDOR_Z_NEAR - CORRIDOR_Z_FAR;
        let z_center = 0.5 * (CORRIDOR_Z_NEAR + CORRIDOR_Z_FAR);
        let half_w = CORRIDOR_WIDTH * 0.5;

        let wall_mat = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0x13, 0x16, 0x1B),
            perceptual_roughness: 0.94,
            metallic: 0.04,
            reflectance: 0.12,
            ..default()
        });
        let floor_mat = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0x17, 0x1A, 0x20),
            perceptual_roughness: 0.78,
            metallic: 0.08,
            reflectance: 0.25,
            ..default()
        });
        let neon_crimson = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xE8, 0x29, 0x52),
            emissive: LinearRgba::rgb(2.2, 0.24, 0.58),
            perceptual_roughness: 0.25,
            ..default()
        });
        let gate_flash = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xFF, 0x30, 0x58),
            emissive: LinearRgba::rgb(7.0, 0.5, 1.1),
            perceptual_roughness: 0.2,
            ..default()
        });
        let pip_alive = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0x1E, 0xF5, 0x64),
            emissive: LinearRgba::rgb(0.3, 4.5, 1.0),
            perceptual_roughness: 0.2,
            ..default()
        });
        let pip_breached = materials.add(StandardMaterial {
            base_color: Color::srgb_u8(0xFF, 0x20, 0x38),
            emissive: LinearRgba::rgb(4.8, 0.25, 0.45),
            perceptual_roughness: 0.2,
            ..default()
        });

        let mut floor_mesh = Mesh::from(Plane3d::new(Vec3::Y, Vec2::new(half_w, length * 0.5)));
        floor_mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
        let mut pip_mesh = Mesh::from(Cuboid::new(0.24, 0.46, 0.08));
        pip_mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;

        Self {
            floor_mesh: meshes.add(floor_mesh),
            floor_mat,
            walls_mesh: meshes.add(build_corridor_walls_mesh(half_w)),
            wall_mat,
            static_neon_mesh: meshes.add(build_static_neon_mesh(length, z_center, half_w)),
            neon_crimson: neon_crimson.clone(),
            gate_mesh: meshes.add(build_breach_gate_mesh(half_w)),
            pip_mesh: meshes.add(pip_mesh),
            indicators: TenZIndicatorMaterials {
                alive: pip_alive,
                breached: pip_breached,
                gate_normal: neon_crimson,
                gate_flash,
            },
        }
    }
}

/// Spawns the complete VCT NA - TenZ neon-framed dark corridor arena using batched cached assets.
pub fn spawn_tenz_corridor_arena(commands: &mut Commands, assets: &TenZArenaAssets) {
    let z_center = 0.5 * (CORRIDOR_Z_NEAR + CORRIDOR_Z_FAR);

    commands.insert_resource(assets.indicators.clone());

    commands.spawn((
        Mesh3d(assets.floor_mesh.clone()),
        MeshMaterial3d(assets.floor_mat.clone()),
        Transform::from_xyz(0.0, 0.0, z_center),
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.walls_mesh.clone()),
        MeshMaterial3d(assets.wall_mat.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.static_neon_mesh.clone()),
        MeshMaterial3d(assets.neon_crimson.clone()),
        Transform::IDENTITY,
        ArenaEntity,
    ));
    commands.spawn((
        Mesh3d(assets.gate_mesh.clone()),
        MeshMaterial3d(assets.neon_crimson.clone()),
        Transform::IDENTITY,
        TenZBreachGate,
        ArenaEntity,
    ));

    for (i, x) in [-0.42f32, 0.0, 0.42].iter().enumerate() {
        commands.spawn((
            Mesh3d(assets.pip_mesh.clone()),
            MeshMaterial3d(assets.indicators.alive.clone()),
            Transform::from_xyz(*x, 0.30, CORRIDOR_Z_FAR + 0.08),
            TenZLifePip(i),
            ArenaEntity,
        ));
    }

    spawn_corridor_lighting(commands);
}

fn spawn_corridor_lighting(commands: &mut Commands) {
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: false,
            illuminance: 10_000.0,
            color: Color::srgb(0.96, 0.96, 1.0),
            ..default()
        },
        Transform::from_xyz(3.0, 12.0, 6.0).looking_at(Vec3::new(0.0, 1.8, -18.0), Vec3::Y),
        ArenaEntity,
    ));

    for z in [-4.0f32, -14.0, -24.0, -32.0] {
        commands.spawn((
            PointLight {
                shadow_maps_enabled: false,
                intensity: 380_000.0,
                range: 22.0,
                color: Color::srgb(0.96, 0.94, 0.98),
                ..default()
            },
            Transform::from_xyz(0.0, CORRIDOR_HEIGHT - 0.35, z),
            ArenaEntity,
        ));
    }
}
