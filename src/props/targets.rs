//! Target prop builders using shared cached mesh & material handles for zero mid-round GPU churn.
#![allow(dead_code)]

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;

use crate::core::config::{ColorsCfg, Settings, TargetCfg, TargetTexture};
use crate::core::hit::{Target, TargetShape};
use crate::core::hit_zone::{HitZone, ReactionTimer, TargetHitbox};
pub use super::target_glow::{
    TargetDecorShape, TargetGlowMaterials, TargetGlowShell, TargetStrokeMaterial,
    TargetStrokeShell,
};
use super::target_glow::{
    create_glow_materials, create_stroke_material, sync_glow_materials, sync_stroke_material,
};

const CAPSULE_BODY_RADIUS: f32 = 0.28;
const CAPSULE_BODY_CYL_LENGTH: f32 = 0.78;
const CAPSULE_BODY_HALF_HEIGHT: f32 = CAPSULE_BODY_CYL_LENGTH * 0.5 + CAPSULE_BODY_RADIUS; // 0.67m
const CAPSULE_HEAD_RADIUS: f32 = 0.16;
const CAPSULE_HEAD_GAP: f32 = 0.03;
pub const CAPSULE_HEAD_Y: f32 =
    CAPSULE_BODY_HALF_HEIGHT * 2.0 + CAPSULE_HEAD_GAP + CAPSULE_HEAD_RADIUS;

/// Shared material for all targets across every task (color, texture finish, opacity).
#[derive(Resource)]
pub struct TargetMaterial(pub Handle<StandardMaterial>);

/// Pre-allocated unit & primitive mesh handles shared across all target & particle spawns.
#[derive(Resource)]
pub struct TargetMeshes {
    pub unit_sphere: Handle<Mesh>,
    pub unit_cuboid: Handle<Mesh>,
    pub capsule_body: Handle<Mesh>,
    pub particle_sphere: Handle<Mesh>,
}

fn render_only(mut mesh: Mesh) -> Mesh {
    mesh.asset_usage = RenderAssetUsages::RENDER_WORLD;
    mesh
}

fn build_target_material(rgb: [u8; 3], cfg: &TargetCfg) -> StandardMaterial {
    let opacity = cfg.opacity.clamp(0.10, 1.0);
    let alpha_u8 = (opacity * 255.0).round().clamp(1.0, 255.0) as u8;
    let base_color = Color::srgba_u8(rgb[0], rgb[1], rgb[2], alpha_u8);
    let alpha_mode = if opacity >= 0.995 {
        AlphaMode::Opaque
    } else {
        AlphaMode::Blend
    };

    match cfg.texture {
        TargetTexture::Matte => StandardMaterial {
            base_color,
            perceptual_roughness: 0.88,
            metallic: 0.0,
            reflectance: 0.18,
            clearcoat: 0.0,
            clearcoat_perceptual_roughness: 0.5,
            alpha_mode,
            ..default()
        },
        TargetTexture::Glassy => StandardMaterial {
            base_color,
            perceptual_roughness: 0.08,
            metallic: 0.12,
            reflectance: 0.78,
            clearcoat: 0.85,
            clearcoat_perceptual_roughness: 0.06,
            alpha_mode,
            ..default()
        },
    }
}

/// Allocates shared target & particle mesh handles once at startup (GPU-only after upload).
pub fn create_target_meshes(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>) {
    commands.insert_resource(TargetMeshes {
        unit_sphere: meshes.add(render_only(Sphere::new(1.0).mesh().uv(24, 14))),
        unit_cuboid: meshes.add(render_only(Mesh::from(Cuboid::new(1.0, 1.0, 1.0)))),
        capsule_body: meshes.add(render_only(
            Capsule3d::new(CAPSULE_BODY_RADIUS, CAPSULE_BODY_CYL_LENGTH)
                .mesh()
                .longitudes(20)
                .latitudes(10)
                .build(),
        )),
        particle_sphere: meshes.add(render_only(Sphere::new(1.0).mesh().uv(8, 5))),
    });
}

/// Creates the shared target & outer-glow materials, synced whenever settings change.
pub fn create_target_material(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
    settings: Option<Res<Settings>>,
) {
    let rgb = settings
        .as_ref()
        .map(|s| s.colors.target)
        .unwrap_or(ColorsCfg::default().target);
    let cfg = settings
        .as_ref()
        .map(|s| s.target)
        .unwrap_or_default();

    commands.insert_resource(TargetMaterial(
        materials.add(build_target_material(rgb, &cfg)),
    ));
    commands.insert_resource(create_stroke_material(
        &mut materials,
        cfg.stroke_color,
        cfg.opacity,
    ));
    commands.insert_resource(create_glow_materials(&mut materials, cfg.glow_color));
}

/// Syncs shared target, stroke, and outer-glow materials & visibility whenever target settings change.
#[allow(clippy::too_many_arguments)]
pub fn update_target_material(
    settings: Res<Settings>,
    target_material: Option<Res<TargetMaterial>>,
    stroke_material: Option<Res<TargetStrokeMaterial>>,
    glow_materials: Option<Res<TargetGlowMaterials>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut stroke_shells: Query<&mut Visibility, (With<TargetStrokeShell>, Without<TargetGlowShell>)>,
    mut glow_shells: Query<&mut Visibility, (With<TargetGlowShell>, Without<TargetStrokeShell>)>,
    mut last_state: Local<Option<([u8; 3], TargetCfg)>>,
) {
    let current = (settings.colors.target, settings.target);
    if !settings.is_changed() || *last_state == Some(current) {
        return;
    }
    let prev = *last_state;
    *last_state = Some(current);

    let (rgb, cfg) = current;
    if let Some(target_material) = target_material
        && let Some(mut material) = materials.get_mut(&target_material.0)
    {
        *material = build_target_material(rgb, &cfg);
    }

    if let Some(stroke) = stroke_material
        && prev.is_none_or(|(_, old)| {
            old.stroke_color != cfg.stroke_color || (old.opacity - cfg.opacity).abs() > 1e-3
        })
    {
        sync_stroke_material(&mut materials, &stroke, cfg.stroke_color, cfg.opacity);
    }

    if prev.is_none_or(|(_, old)| old.stroke != cfg.stroke) {
        let vis = if cfg.stroke {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for mut shell_vis in &mut stroke_shells {
            *shell_vis = vis;
        }
    }

    if let Some(glow) = glow_materials
        && prev.is_none_or(|(_, old)| old.glow_color != cfg.glow_color)
    {
        sync_glow_materials(&mut materials, &glow, cfg.glow_color);
    }

    if prev.is_none_or(|(_, old)| old.outer_glow != cfg.outer_glow) {
        let vis = if cfg.outer_glow {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        for mut shell_vis in &mut glow_shells {
            *shell_vis = vis;
        }
    }
}

/// Spawns a spherical target reusing the shared unit-sphere mesh handle.
pub fn spawn_sphere(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    pos: Vec3,
    radius: f32,
    lifetime: Option<f32>,
) -> Entity {
    commands
        .spawn((
            Mesh3d(target_meshes.unit_sphere.clone()),
            MeshMaterial3d(material.0.clone()),
            Transform::from_translation(pos).with_scale(Vec3::splat(radius)),
            Target {
                shape: TargetShape::Sphere { radius },
                lifetime,
            },
        ))
        .id()
}

/// Spawns an axis-aligned box target reusing the shared unit-cuboid mesh handle.
pub fn spawn_box(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    pos: Vec3,
    half_extents: Vec3,
    lifetime: Option<f32>,
) -> Entity {
    commands
        .spawn((
            Mesh3d(target_meshes.unit_cuboid.clone()),
            MeshMaterial3d(material.0.clone()),
            Transform::from_translation(pos).with_scale(half_extents * 2.0),
            Target {
                shape: TargetShape::Box { half_extents },
                lifetime,
            },
        ))
        .id()
}

/// Spawns a capsule-bot target (vertical capsule body + sphere head) reusing shared mesh handles.
pub fn spawn_capsule_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: Handle<StandardMaterial>,
    pos: Vec3,
) -> Entity {
    spawn_capsule_bot(commands, target_meshes, material, pos, true)
}

/// Spawns the same capsule-bot target with only the head registered as a hittable [`Target`];
/// the body renders identically (with stroke/glow) so body shots count as misses.
pub fn spawn_headshot_capsule_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: Handle<StandardMaterial>,
    pos: Vec3,
) -> Entity {
    spawn_capsule_bot(commands, target_meshes, material, pos, false)
}

fn spawn_capsule_bot(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: Handle<StandardMaterial>,
    pos: Vec3,
    body_is_hitbox: bool,
) -> Entity {
    let parent = commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::default(),
            ReactionTimer::new(),
        ))
        .id();

    commands.spawn((
        Mesh3d(target_meshes.unit_sphere.clone()),
        MeshMaterial3d(material.clone()),
        Transform::from_translation(Vec3::new(0.0, CAPSULE_HEAD_Y, 0.0))
            .with_scale(Vec3::splat(CAPSULE_HEAD_RADIUS)),
        Target {
            shape: TargetShape::Sphere {
                radius: CAPSULE_HEAD_RADIUS,
            },
            lifetime: None,
        },
        TargetHitbox {
            zone: HitZone::Head,
        },
        ChildOf(parent),
    ));

    let body_shape = TargetShape::Box {
        half_extents: Vec3::new(
            CAPSULE_BODY_RADIUS,
            CAPSULE_BODY_HALF_HEIGHT,
            CAPSULE_BODY_RADIUS,
        ),
    };
    let mut body = commands.spawn((
        Mesh3d(target_meshes.capsule_body.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(Vec3::new(0.0, CAPSULE_BODY_HALF_HEIGHT, 0.0)),
        ChildOf(parent),
    ));
    if body_is_hitbox {
        body.insert((
            Target {
                shape: body_shape,
                lifetime: None,
            },
            TargetHitbox {
                zone: HitZone::Body,
            },
        ));
    } else {
        body.insert(TargetDecorShape(body_shape));
    }

    parent
}
