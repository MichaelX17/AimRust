//! Level 4 Sunlit Octagonal Sky Atrium:
//! Crisp white 8-sided walls, vibrant matte teal floor, concentric silver/cyan/charcoal
//! central landing pad, 12 perimeter black & cyan cylindrical bollards, giant skylight oculus,
//! and bright turquoise skybox with white cloud clusters overhead.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::world::open_horizon_arena::build_sky_gradient_mesh;

use super::meshes::{
    build_annulus_mesh, build_curved_ledge_mesh, build_polygonal_annulus_mesh,
    build_polygonal_wall_mesh, merge_transformed_meshes,
};
use super::{
    ATRIUM_HEIGHT, ATRIUM_TURRET_COUNT, ATRIUM_TURRET_RING_RADIUS, ArenaPalette, LEVEL_RADII,
    LEVEL_Y, SHAFT_RADIUS, StaticPart,
};

const OCTAGON_SIDES: u32 = 8;
const OCULUS_RADIUS: f32 = 8.2;

/// Builds all cached Level 4 Sunlit Octagonal Sky Atrium parts (merging 12 bollards -> 3 meshes
/// and 10 cloud puffs -> 1 mesh).
pub(super) fn build_level_4_atrium(
    parts: &mut Vec<StaticPart>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    palette: &ArenaPalette,
) {
    let floor_y = LEVEL_Y[3];
    let ceiling_y = floor_y + ATRIUM_HEIGHT;
    let radius = LEVEL_RADII[3];

    parts.push((
        meshes.add(build_polygonal_wall_mesh(radius, ATRIUM_HEIGHT, OCTAGON_SIDES)),
        palette.atrium_wall.clone(),
        Transform::from_xyz(0.0, floor_y, 0.0),
    ));
    parts.push((
        meshes.add(build_polygonal_annulus_mesh(
            4.55,
            radius + 0.08,
            OCTAGON_SIDES,
            8,
            true,
        )),
        palette.atrium_teal.clone(),
        Transform::from_xyz(0.0, floor_y, 0.0),
    ));

    build_landing_pad_rings(parts, meshes, palette, floor_y);
    build_perimeter_bollards(parts, meshes, palette, floor_y);
    build_skylight_ceiling(parts, meshes, palette, ceiling_y, radius);
    build_atrium_sky_and_clouds(parts, meshes, materials, palette, floor_y);
}

fn build_landing_pad_rings(
    parts: &mut Vec<StaticPart>,
    meshes: &mut Assets<Mesh>,
    palette: &ArenaPalette,
    floor_y: f32,
) {
    let rings: [(f32, f32, f32, &Handle<StandardMaterial>); 5] = [
        (SHAFT_RADIUS, SHAFT_RADIUS + 0.17, 0.015, &palette.cyan_glow),
        (SHAFT_RADIUS + 0.17, 3.06, 0.012, &palette.charcoal),
        (3.06, 4.00, 0.008, &palette.atrium_silver),
        (4.00, 4.20, 0.014, &palette.cyan_glow),
        (4.20, 4.56, 0.010, &palette.charcoal),
    ];

    for (inner_r, outer_r, y_offset, mat) in rings {
        parts.push((
            meshes.add(build_annulus_mesh(inner_r, outer_r, 64, true)),
            mat.clone(),
            Transform::from_xyz(0.0, floor_y + y_offset, 0.0),
        ));
    }
}

fn build_perimeter_bollards(
    parts: &mut Vec<StaticPart>,
    meshes: &mut Assets<Mesh>,
    palette: &ArenaPalette,
    floor_y: f32,
) {
    let cap_mesh = Cylinder::new(0.32, 0.14).mesh().resolution(18).build();
    let glow_mesh = Cylinder::new(0.285, 0.05).mesh().resolution(18).build();
    let body_mesh = Cylinder::new(0.245, 1.02).mesh().resolution(18).build();
    let mark_mesh = Mesh::from(Cuboid::new(0.07, 0.24, 0.025));

    let mut charcoal_parts: Vec<(&Mesh, Transform)> = Vec::with_capacity(ATRIUM_TURRET_COUNT * 3);
    let mut cyan_parts: Vec<(&Mesh, Transform)> = Vec::with_capacity(ATRIUM_TURRET_COUNT * 2);
    let mut accent_parts: Vec<(&Mesh, Transform)> = Vec::with_capacity(ATRIUM_TURRET_COUNT);

    for i in 0..ATRIUM_TURRET_COUNT {
        let angle = (i as f32 + 0.5) / ATRIUM_TURRET_COUNT as f32 * TAU;
        let x = ATRIUM_TURRET_RING_RADIUS * angle.sin();
        let z = -ATRIUM_TURRET_RING_RADIUS * angle.cos();
        let parent = Transform::from_xyz(x, floor_y, z).looking_at(Vec3::new(0.0, floor_y, 0.0), Vec3::Y);

        charcoal_parts.push((&cap_mesh, parent * Transform::from_xyz(0.0, 0.07, 0.0)));
        charcoal_parts.push((&body_mesh, parent * Transform::from_xyz(0.0, 0.70, 0.0)));
        charcoal_parts.push((&cap_mesh, parent * Transform::from_xyz(0.0, 1.33, 0.0)));

        cyan_parts.push((&glow_mesh, parent * Transform::from_xyz(0.0, 0.165, 0.0)));
        cyan_parts.push((&glow_mesh, parent * Transform::from_xyz(0.0, 1.235, 0.0)));

        accent_parts.push((&mark_mesh, parent * Transform::from_xyz(0.0, 0.72, -0.245)));
    }

    parts.push((
        meshes.add(merge_transformed_meshes(&charcoal_parts)),
        palette.charcoal.clone(),
        Transform::IDENTITY,
    ));
    parts.push((
        meshes.add(merge_transformed_meshes(&cyan_parts)),
        palette.cyan_glow.clone(),
        Transform::IDENTITY,
    ));
    parts.push((
        meshes.add(merge_transformed_meshes(&accent_parts)),
        palette.bollard_accent.clone(),
        Transform::IDENTITY,
    ));
}

fn build_skylight_ceiling(
    parts: &mut Vec<StaticPart>,
    meshes: &mut Assets<Mesh>,
    palette: &ArenaPalette,
    ceiling_y: f32,
    radius: f32,
) {
    parts.push((
        meshes.add(build_polygonal_annulus_mesh(
            OCULUS_RADIUS,
            radius + 0.08,
            OCTAGON_SIDES,
            8,
            false,
        )),
        palette.atrium_ceiling.clone(),
        Transform::from_xyz(0.0, ceiling_y, 0.0),
    ));
    parts.push((
        meshes.add(build_curved_ledge_mesh(
            OCULUS_RADIUS - 0.15,
            OCULUS_RADIUS + 0.30,
            0.38,
            0.0,
            TAU,
            64,
        )),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, ceiling_y + 0.16, 0.0),
    ));
    parts.push((
        meshes.add(build_curved_ledge_mesh(
            OCULUS_RADIUS - 0.24,
            OCULUS_RADIUS - 0.12,
            0.12,
            0.0,
            TAU,
            64,
        )),
        palette.cyan_glow.clone(),
        Transform::from_xyz(0.0, ceiling_y - 0.12, 0.0),
    ));
}

fn build_atrium_sky_and_clouds(
    parts: &mut Vec<StaticPart>,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    palette: &ArenaPalette,
    floor_y: f32,
) {
    let sky_mat = materials.add(StandardMaterial {
        unlit: true,
        perceptual_roughness: 1.0,
        ..default()
    });

    let sky_mesh = build_sky_gradient_mesh(
        95.0,
        32,
        12,
        [0.68, 0.96, 0.96, 1.0],
        [0.48, 0.90, 0.91, 1.0],
        [0.36, 0.83, 0.88, 1.0],
    );
    parts.push((
        meshes.add(sky_mesh),
        sky_mat,
        Transform::from_xyz(0.0, floor_y + 6.0, 0.0),
    ));

    let puff_mesh = Sphere::new(1.0).mesh().uv(12, 8);
    let puffs: [(Vec3, Vec3); 10] = [
        (Vec3::new(-4.5, 36.0, -7.5), Vec3::new(5.8, 2.4, 4.6)),
        (Vec3::new(-0.8, 37.2, -9.0), Vec3::new(6.5, 2.8, 5.2)),
        (Vec3::new(3.8, 36.5, -6.8), Vec3::new(5.2, 2.3, 4.4)),
        (Vec3::new(6.8, 38.0, 3.0), Vec3::new(6.0, 2.5, 5.0)),
        (Vec3::new(3.2, 39.2, 6.4), Vec3::new(5.0, 2.2, 4.2)),
        (Vec3::new(-6.2, 38.5, 4.8), Vec3::new(5.6, 2.4, 4.8)),
        (Vec3::new(-2.4, 39.8, 7.5), Vec3::new(4.8, 2.0, 4.0)),
        (Vec3::new(0.2, 41.0, -1.8), Vec3::new(4.2, 1.8, 3.6)),
        (Vec3::new(-8.5, 35.0, -2.0), Vec3::new(5.5, 2.2, 4.5)),
        (Vec3::new(8.5, 35.5, -3.5), Vec3::new(5.4, 2.2, 4.5)),
    ];

    let cloud_parts: Vec<(&Mesh, Transform)> = puffs
        .iter()
        .map(|&(offset, scale)| {
            (
                &puff_mesh,
                Transform::from_translation(Vec3::new(offset.x, floor_y + offset.y, offset.z))
                    .with_scale(scale),
            )
        })
        .collect();

    parts.push((
        meshes.add(merge_transformed_meshes(&cloud_parts)),
        palette.cloud_white.clone(),
        Transform::IDENTITY,
    ));
}
