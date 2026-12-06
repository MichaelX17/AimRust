//! Optional inverted-hull target stroke outline and outer glow halo attached uniformly
//! to every spawned [`Target`].

use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::prelude::*;
use bevy::render::render_resource::Face;

use crate::core::config::Settings;
use crate::core::hit::{Target, TargetShape};

use super::targets::TargetMeshes;

/// Shared unlit inverted-hull material for the optional crisp target outline stroke.
#[derive(Resource)]
pub struct TargetStrokeMaterial(pub Handle<StandardMaterial>);

/// Concentric unlit inverted-hull materials used to render the optional outer glow halo.
#[derive(Resource)]
pub struct TargetGlowMaterials {
    pub layers: [Handle<StandardMaterial>; 3],
}

/// Marker on crisp outline-stroke child meshes attached to targets.
#[derive(Component)]
pub struct TargetStrokeShell;

/// Marker on outer-glow halo child meshes attached to targets.
#[derive(Component)]
pub struct TargetGlowShell;

/// Attaches the same target stroke & outer-glow shells to visual-only target parts
/// (e.g., non-scorable capsule bot bodies in headshot-only modes).
#[derive(Component, Clone, Copy)]
pub struct TargetDecorShape(pub TargetShape);

/// Crisp outline stroke expansion (tight against target silhouette).
const STROKE_SPHERE_SCALE: f32 = 1.045;
const STROKE_CAPSULE_SCALE: Vec3 = Vec3::new(1.06, 1.022, 1.06);

/// Concentric halo expansion factors and alpha falloff (outside stroke -> outer feather).
const GLOW_LAYER_ALPHAS: [f32; 3] = [0.55, 0.30, 0.12];
const GLOW_SPHERE_SCALES: [f32; 3] = [1.10, 1.19, 1.30];
const GLOW_CAPSULE_SCALES: [Vec3; 3] = [
    Vec3::new(1.14, 1.05, 1.14),
    Vec3::new(1.24, 1.09, 1.24),
    Vec3::new(1.36, 1.13, 1.36),
];

pub fn build_stroke_material(rgb: [u8; 3], target_opacity: f32) -> StandardMaterial {
    let opacity = target_opacity.clamp(0.10, 1.0);
    let (base_color, alpha_mode) = if opacity >= 0.995 {
        (Color::srgb_u8(rgb[0], rgb[1], rgb[2]), AlphaMode::Opaque)
    } else {
        let alpha_u8 = (opacity * 0.90 * 255.0).round().clamp(1.0, 255.0) as u8;
        (
            Color::srgba_u8(rgb[0], rgb[1], rgb[2], alpha_u8),
            AlphaMode::Blend,
        )
    };
    StandardMaterial {
        base_color,
        unlit: true,
        cull_mode: Some(Face::Front),
        alpha_mode,
        ..default()
    }
}

pub fn create_stroke_material(
    materials: &mut Assets<StandardMaterial>,
    stroke_rgb: [u8; 3],
    target_opacity: f32,
) -> TargetStrokeMaterial {
    TargetStrokeMaterial(materials.add(build_stroke_material(stroke_rgb, target_opacity)))
}

pub fn sync_stroke_material(
    materials: &mut Assets<StandardMaterial>,
    stroke: &TargetStrokeMaterial,
    stroke_rgb: [u8; 3],
    target_opacity: f32,
) {
    if let Some(mut material) = materials.get_mut(&stroke.0) {
        *material = build_stroke_material(stroke_rgb, target_opacity);
    }
}

pub fn build_glow_material(rgb: [u8; 3], alpha: f32) -> StandardMaterial {
    let alpha_u8 = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    StandardMaterial {
        base_color: Color::srgba_u8(rgb[0], rgb[1], rgb[2], alpha_u8),
        unlit: true,
        cull_mode: Some(Face::Front),
        alpha_mode: AlphaMode::Blend,
        ..default()
    }
}

pub fn create_glow_materials(
    materials: &mut Assets<StandardMaterial>,
    glow_rgb: [u8; 3],
) -> TargetGlowMaterials {
    TargetGlowMaterials {
        layers: GLOW_LAYER_ALPHAS.map(|alpha| materials.add(build_glow_material(glow_rgb, alpha))),
    }
}

pub fn sync_glow_materials(
    materials: &mut Assets<StandardMaterial>,
    glow: &TargetGlowMaterials,
    glow_rgb: [u8; 3],
) {
    for (handle, alpha) in glow.layers.iter().zip(GLOW_LAYER_ALPHAS) {
        if let Some(mut material) = materials.get_mut(handle) {
            *material = build_glow_material(glow_rgb, alpha);
        }
    }
}

/// Automatically attaches inverted-hull stroke and outer-glow shells to every spawned [`Target`]
/// and visual-only [`TargetDecorShape`].
#[allow(clippy::type_complexity)]
pub fn attach_target_glow_shells(
    mut commands: Commands,
    settings: Res<Settings>,
    target_meshes: Option<Res<TargetMeshes>>,
    stroke_material: Option<Res<TargetStrokeMaterial>>,
    glow_materials: Option<Res<TargetGlowMaterials>>,
    new_targets: Query<(Entity, &Target, &Mesh3d), Added<Target>>,
    new_decor: Query<(Entity, &TargetDecorShape, &Mesh3d), (Added<TargetDecorShape>, Without<Target>)>,
) {
    let (Some(target_meshes), Some(stroke_material), Some(glow_materials)) =
        (target_meshes, stroke_material, glow_materials)
    else {
        return;
    };
    let stroke_vis = if settings.target.stroke {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let glow_vis = if settings.target.outer_glow {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };

    let items = new_targets
        .iter()
        .map(|(e, t, m)| (e, t.shape, m))
        .chain(new_decor.iter().map(|(e, d, m)| (e, d.0, m)));

    for (entity, shape, mesh) in items {
        let is_capsule = mesh.0 == target_meshes.capsule_body;
        let stroke_scale = shell_scale(shape, is_capsule, STROKE_SPHERE_SCALE, STROKE_CAPSULE_SCALE);
        commands.spawn((
            Mesh3d(mesh.0.clone()),
            MeshMaterial3d(stroke_material.0.clone()),
            Transform::from_scale(stroke_scale),
            stroke_vis,
            NotShadowCaster,
            NotShadowReceiver,
            TargetStrokeShell,
            ChildOf(entity),
        ));

        let glow_scales = glow_shell_scales(shape, is_capsule);
        for (scale, mat) in glow_scales.into_iter().zip(glow_materials.layers.iter()) {
            commands.spawn((
                Mesh3d(mesh.0.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_scale(scale),
                glow_vis,
                NotShadowCaster,
                NotShadowReceiver,
                TargetGlowShell,
                ChildOf(entity),
            ));
        }
    }
}

fn shell_scale(
    shape: TargetShape,
    is_capsule: bool,
    sphere_scale: f32,
    capsule_scale: Vec3,
) -> Vec3 {
    if is_capsule {
        return capsule_scale;
    }
    match shape {
        TargetShape::Sphere { .. } => Vec3::splat(sphere_scale),
        TargetShape::Box { half_extents } => {
            let min_axis = half_extents.min_element().max(1e-3);
            let safe = half_extents.max(Vec3::splat(1e-3));
            let pad = min_axis * (sphere_scale - 1.0);
            Vec3::ONE + Vec3::splat(pad) / safe
        }
    }
}

fn glow_shell_scales(shape: TargetShape, is_capsule: bool) -> [Vec3; 3] {
    [0, 1, 2].map(|i| shell_scale(shape, is_capsule, GLOW_SPHERE_SCALES[i], GLOW_CAPSULE_SCALES[i]))
}
