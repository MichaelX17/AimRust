//! Lower 3 cylindrical chambers, Level 1 curved catwalk ledges, vertical fluted shafts,
//! overhead gantry pods, and the moving central circular elevator platform.

use std::f32::consts::TAU;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;

use crate::world::cylinder_arena::build_inward_cylinder_mesh;

use super::meshes::{build_annulus_mesh, build_curved_ledge_mesh, build_fluted_shaft_mesh};
use super::{
    ArenaPalette, CHAMBER_HEIGHT, LEVEL_RADII, LEVEL_Y, LEVEL1_LEDGE_YS, SHAFT_HEIGHT,
    SHAFT_RADIUS, StaticPart,
};

fn render_only(mut mesh: Mesh) -> Mesh {
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh
}

/// Shared radius-independent meshes reused across all 3 lower cylindrical chambers.
pub(super) struct SharedChamberMeshes {
    floor_cyan_rim: Handle<Mesh>,
    floor_dark_collar: Handle<Mesh>,
    floor_ref_ring: Handle<Mesh>,
    ceiling_recess_ring: Handle<Mesh>,
    ceiling_cyan_rim: Handle<Mesh>,
    pod_outer: Handle<Mesh>,
    pod_body: Handle<Mesh>,
    pod_strip: Handle<Mesh>,
}

/// Radius-dependent chamber meshes (shared between Level 1 & Level 2 which both use `r = 13.5`).
pub(super) struct RadiusChamberMeshes {
    wall: Handle<Mesh>,
    floor: Handle<Mesh>,
    baseboard: Handle<Mesh>,
    ceiling: Handle<Mesh>,
}

impl SharedChamberMeshes {
    pub(super) fn create(meshes: &mut Assets<Mesh>) -> Self {
        let outer_arc = 32.0f32.to_radians();
        let body_arc = 25.0f32.to_radians();
        let strip_arc = 22.0f32.to_radians();
        Self {
            floor_cyan_rim: meshes.add(build_annulus_mesh(SHAFT_RADIUS, SHAFT_RADIUS + 0.16, 64, true)),
            floor_dark_collar: meshes.add(build_annulus_mesh(SHAFT_RADIUS + 0.16, SHAFT_RADIUS + 0.65, 64, true)),
            floor_ref_ring: meshes.add(build_annulus_mesh(4.85, 5.30, 64, true)),
            ceiling_recess_ring: meshes.add(build_curved_ledge_mesh(
                SHAFT_RADIUS,
                SHAFT_RADIUS + 0.85,
                0.30,
                0.0,
                TAU,
                64,
            )),
            ceiling_cyan_rim: meshes.add(build_annulus_mesh(SHAFT_RADIUS, SHAFT_RADIUS + 0.14, 64, false)),
            pod_outer: meshes.add(build_curved_ledge_mesh(
                SHAFT_RADIUS + 0.65,
                SHAFT_RADIUS + 1.40,
                0.26,
                -outer_arc,
                outer_arc,
                24,
            )),
            pod_body: meshes.add(build_curved_ledge_mesh(
                SHAFT_RADIUS + 0.74,
                SHAFT_RADIUS + 1.28,
                0.54,
                -body_arc,
                body_arc,
                20,
            )),
            pod_strip: meshes.add(build_curved_ledge_mesh(
                SHAFT_RADIUS + 0.62,
                SHAFT_RADIUS + 0.72,
                0.09,
                -strip_arc,
                strip_arc,
                18,
            )),
        }
    }
}

impl RadiusChamberMeshes {
    pub(super) fn create(meshes: &mut Assets<Mesh>, radius: f32) -> Self {
        Self {
            wall: meshes.add(build_inward_cylinder_mesh(radius, CHAMBER_HEIGHT, 72)),
            floor: meshes.add(build_annulus_mesh(SHAFT_RADIUS + 0.65, radius + 0.05, 72, true)),
            baseboard: meshes.add(build_curved_ledge_mesh(
                radius - 0.16,
                radius + 0.05,
                0.22,
                0.0,
                TAU,
                72,
            )),
            ceiling: meshes.add(build_annulus_mesh(SHAFT_RADIUS, radius + 0.05, 72, false)),
        }
    }
}

/// Builds the cached parts for the moving circular elevator platform.
pub(super) fn build_elevator_parts(
    meshes: &mut Assets<Mesh>,
    palette: &ArenaPalette,
) -> Vec<StaticPart> {
    vec![
        (
            meshes.add(render_only(Mesh::from(Cylinder::new(2.22, 0.24)))),
            palette.elevator_deck.clone(),
            Transform::from_xyz(0.0, -0.12, 0.0),
        ),
        (
            meshes.add(build_annulus_mesh(1.90, 2.00, 64, true)),
            palette.charcoal.clone(),
            Transform::from_xyz(0.0, 0.004, 0.0),
        ),
        (
            meshes.add(build_annulus_mesh(2.14, 2.38, 64, true)),
            palette.cyan_glow.clone(),
            Transform::from_xyz(0.0, 0.008, 0.0),
        ),
        (
            meshes.add(render_only(Mesh::from(Cylinder::new(2.38, 0.70)))),
            palette.charcoal.clone(),
            Transform::from_xyz(0.0, -0.37, 0.0),
        ),
    ]
}

/// Builds cached parts for Level 1 (base chamber + pit well + lower curb + 4 curved ledges).
pub(super) fn build_level_1(
    parts: &mut Vec<StaticPart>,
    meshes: &mut Assets<Mesh>,
    palette: &ArenaPalette,
    shared: &SharedChamberMeshes,
    r_meshes: &RadiusChamberMeshes,
) {
    let radius = LEVEL_RADII[0];
    push_clean_chamber(parts, palette, shared, r_meshes, LEVEL_Y[0]);

    parts.push((
        meshes.add(build_inward_cylinder_mesh(SHAFT_RADIUS, 2.2, 48)),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, -2.2, 0.0),
    ));
    parts.push((
        meshes.add(render_only(Mesh::from(Circle::new(SHAFT_RADIUS + 0.1)))),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, -2.2, 0.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));
    parts.push((
        meshes.add(build_curved_ledge_mesh(
            radius - 1.05,
            radius + 0.05,
            0.55,
            0.0,
            TAU,
            72,
        )),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, 0.55, 0.0),
    ));

    let ledge_half_degs: [f32; 4] = [135.0, 125.0, 110.0, 78.0];
    for (&ledge_y, &half_deg) in LEVEL1_LEDGE_YS[1..].iter().zip(ledge_half_degs.iter()) {
        let half_rad = half_deg.to_radians();
        parts.push((
            meshes.add(build_curved_ledge_mesh(
                radius - 1.15,
                radius + 0.05,
                0.24,
                -half_rad,
                half_rad,
                56,
            )),
            palette.charcoal.clone(),
            Transform::from_xyz(0.0, ledge_y, 0.0),
        ));
    }
}

/// Pushes a clean slate cylindrical chamber reusing deduplicated handles.
pub(super) fn push_clean_chamber(
    parts: &mut Vec<StaticPart>,
    palette: &ArenaPalette,
    shared: &SharedChamberMeshes,
    r_meshes: &RadiusChamberMeshes,
    floor_y: f32,
) {
    let ceiling_y = floor_y + CHAMBER_HEIGHT;

    parts.push((
        r_meshes.wall.clone(),
        palette.slate_wall.clone(),
        Transform::from_xyz(0.0, floor_y, 0.0),
    ));
    parts.push((
        shared.floor_cyan_rim.clone(),
        palette.cyan_glow.clone(),
        Transform::from_xyz(0.0, floor_y + 0.012, 0.0),
    ));
    parts.push((
        shared.floor_dark_collar.clone(),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, floor_y + 0.008, 0.0),
    ));
    parts.push((
        r_meshes.floor.clone(),
        palette.slate_floor.clone(),
        Transform::from_xyz(0.0, floor_y, 0.0),
    ));
    parts.push((
        shared.floor_ref_ring.clone(),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, floor_y + 0.010, 0.0),
    ));
    parts.push((
        r_meshes.baseboard.clone(),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, floor_y + 0.22, 0.0),
    ));
    parts.push((
        r_meshes.ceiling.clone(),
        palette.slate_ceiling.clone(),
        Transform::from_xyz(0.0, ceiling_y, 0.0),
    ));
    parts.push((
        shared.ceiling_recess_ring.clone(),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, ceiling_y, 0.0),
    ));
    parts.push((
        shared.ceiling_cyan_rim.clone(),
        palette.cyan_glow.clone(),
        Transform::from_xyz(0.0, ceiling_y - 0.305, 0.0),
    ));
    parts.push((
        shared.pod_outer.clone(),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, ceiling_y - 0.10, 0.0),
    ));
    parts.push((
        shared.pod_body.clone(),
        palette.charcoal.clone(),
        Transform::from_xyz(0.0, ceiling_y - 0.36, 0.0),
    ));
    parts.push((
        shared.pod_strip.clone(),
        palette.cyan_glow.clone(),
        Transform::from_xyz(0.0, ceiling_y - 0.20, 0.0),
    ));
}

/// Builds cached shaft wall & seam ring parts for all 3 connecting vertical shafts.
pub(super) fn build_shafts(
    parts: &mut Vec<StaticPart>,
    meshes: &mut Assets<Mesh>,
    palette: &ArenaPalette,
    floor_ys: &[f32],
) {
    let shaft_mesh = meshes.add(build_fluted_shaft_mesh(SHAFT_RADIUS, SHAFT_HEIGHT, 96, 0.045));
    let seam_mesh = meshes.add(build_curved_ledge_mesh(
        SHAFT_RADIUS - 0.03,
        SHAFT_RADIUS + 0.04,
        0.08,
        0.0,
        TAU,
        64,
    ));

    for &floor_y in floor_ys {
        let y_start = floor_y + CHAMBER_HEIGHT;
        parts.push((
            shaft_mesh.clone(),
            palette.shaft_wall.clone(),
            Transform::from_xyz(0.0, y_start, 0.0),
        ));

        for step in 1..4 {
            let y = y_start + (step as f32) * (SHAFT_HEIGHT / 4.0);
            parts.push((
                seam_mesh.clone(),
                palette.charcoal.clone(),
                Transform::from_xyz(0.0, y, 0.0),
            ));
        }
    }
}
