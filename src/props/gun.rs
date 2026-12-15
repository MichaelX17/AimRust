use std::path::Path;
use std::time::Duration;

use bevy::gltf::GltfAssetLabel;
use bevy::prelude::*;
use bevy::render::render_resource::Face;

use crate::core::ads::AdsState;
use crate::core::camera::PlayerCamera;
use crate::core::config::{GunCfg, GunHand, Settings};
use crate::core::hit::GameplaySet;
use crate::core::input::Shot;
use crate::core::state::AppState;

/// Default right-handed viewmodel placement in camera space (right, down, forward).
pub const GUN_OFFSET: Vec3 = Vec3::new(0.20, -0.22, -0.45);
pub const GUN_SCALE: f32 = 0.25;
/// +90 degrees around Y: model barrel (+X) points toward -Z.
pub const GUN_ROT: Quat = Quat::from_xyzw(
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
    0.0,
    std::f32::consts::FRAC_1_SQRT_2,
);

/// Computes the customized hip-fire viewmodel translation in camera space.
pub fn gun_base_offset(cfg: &GunCfg) -> Vec3 {
    Vec3::new(
        GUN_OFFSET.x * cfg.hand.sign() + cfg.offset_x.clamp(-0.12, 0.12),
        GUN_OFFSET.y + cfg.offset_y.clamp(-0.12, 0.12),
        GUN_OFFSET.z,
    )
}

/// Computes the viewmodel scale, mirroring along local Z when left-handed.
pub fn gun_base_scale(cfg: &GunCfg) -> Vec3 {
    Vec3::new(GUN_SCALE, GUN_SCALE, GUN_SCALE * cfg.hand.sign())
}

const GUN_SCENE: &str = "models/pistol.glb";
const GUN_FILE: &str = "assets/models/pistol.glb";

#[derive(Component)]
pub struct Gun;

#[derive(Component)]
struct GunViewmodel;

/// Per-mesh material snapshot attached to instantiated gun GLTF descendants so
/// custom paint colors, opacity, and left-hand culling never mutate the shared asset.
#[derive(Component)]
struct GunMaterialOverride {
    original: StandardMaterial,
    handle: Handle<StandardMaterial>,
}

#[derive(Component)]
pub struct GunShootAnim {
    pub timer: Timer,
    pub kick_z: f32,
    pub pitch_rad: f32,
}

impl Default for GunShootAnim {
    fn default() -> Self {
        let mut timer = Timer::from_seconds(0.12, TimerMode::Once);
        timer.tick(Duration::from_secs(1));
        Self {
            timer,
            kick_z: 0.0,
            pitch_rad: 0.0,
        }
    }
}

#[derive(Resource, Default)]
struct GunSceneHandle(Option<Handle<WorldAsset>>);

pub struct GunPlugin;

impl Plugin for GunPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GunSceneHandle>()
            .add_systems(Startup, init_gun_asset)
            .add_systems(OnEnter(AppState::Countdown), spawn_gun)
            .add_systems(
                Update,
                (
                    sync_gun.run_if(|settings: Res<Settings>, state: Res<State<AppState>>| {
                        settings.is_changed() || state.is_changed()
                    }),
                    sync_gun_appearance,
                ),
            )
            .add_systems(
                Update,
                (trigger_hipfire_gun_anim, apply_gun_settings_and_anim)
                    .chain()
                    .in_set(GameplaySet::Feedback)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnEnter(AppState::Results), despawn_gun)
            .add_systems(OnEnter(AppState::Menu), despawn_gun);
    }
}

fn gun_asset_exists() -> bool {
    if Path::new(GUN_FILE).exists() {
        return true;
    }
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join(GUN_FILE).exists()))
        .unwrap_or(false)
}

fn init_gun_asset(asset_server: Res<AssetServer>, mut gun_scene: ResMut<GunSceneHandle>) {
    if !gun_asset_exists() {
        warn!("Pistol viewmodel missing at {GUN_FILE}; skipping gun");
        return;
    }
    gun_scene.0 = Some(asset_server.load(GltfAssetLabel::Scene(0).from_asset(GUN_SCENE)));
}

fn spawn_model(
    commands: &mut Commands,
    gun_scene: &GunSceneHandle,
    camera: Entity,
    cfg: &GunCfg,
) -> bool {
    let Some(scene) = gun_scene.0.as_ref() else {
        return false;
    };

    commands.spawn((
        Gun,
        WorldAssetRoot(scene.clone()),
        Transform::from_translation(gun_base_offset(cfg))
            .with_rotation(GUN_ROT)
            .with_scale(gun_base_scale(cfg)),
        ChildOf(camera),
        GunViewmodel,
        GunShootAnim::default(),
    ));
    true
}

/// Triggers procedural shooting animation on the gun model only when in hip-fire mode (No ADS).
fn trigger_hipfire_gun_anim(
    settings: Res<Settings>,
    ads: Res<AdsState>,
    mut shots: MessageReader<Shot>,
    mut gun_query: Query<&mut GunShootAnim, With<Gun>>,
) {
    let mut has_shot = false;
    for _ in shots.read() {
        has_shot = true;
    }

    if !has_shot || !settings.recoil_enabled {
        return;
    }

    // If currently in ADS / zoomed mode, do nothing (keep gun steady)
    let in_ads = ads.progress > 0.05 || ads.is_active;
    if in_ads {
        return;
    }

    for mut anim in &mut gun_query {
        anim.timer.reset();
        anim.kick_z = 0.08;
        anim.pitch_rad = 0.06;
    }
}

/// Updates gun transform during hip-fire recoil decay without mutating Transform while idle.
fn apply_gun_settings_and_anim(
    time: Res<Time>,
    settings: Res<Settings>,
    ads: Res<AdsState>,
    mut gun_query: Query<(&mut Transform, &mut GunShootAnim), With<Gun>>,
) {
    if ads.progress > 0.05 || ads.is_active {
        return;
    }

    let base_offset = gun_base_offset(&settings.gun);
    for (mut transform, mut anim) in &mut gun_query {
        if anim.timer.is_finished() {
            continue;
        }
        anim.timer.tick(time.delta());
        let t = if anim.timer.is_finished() {
            0.0
        } else {
            1.0 - anim.timer.fraction()
        };

        transform.translation = base_offset + Vec3::new(0.0, 0.0, anim.kick_z * t);
        transform.rotation = GUN_ROT * Quat::from_rotation_x(anim.pitch_rad * t);
    }
}

fn spawn_gun(
    mut commands: Commands,
    gun_scene: Res<GunSceneHandle>,
    settings: Res<Settings>,
    cameras: Query<Entity, With<PlayerCamera>>,
    existing: Query<Entity, With<GunViewmodel>>,
) {
    if !settings.show_gun || !existing.is_empty() {
        return;
    }
    if let Ok(camera) = cameras.single() {
        spawn_model(&mut commands, &gun_scene, camera, &settings.gun);
    }
}

fn despawn_gun(mut commands: Commands, gun: Query<Entity, With<GunViewmodel>>) {
    for entity in &gun {
        commands.entity(entity).despawn();
    }
}

/// Applies live `show_gun` and viewmodel transform changes while keeping the gun during pause.
fn sync_gun(
    mut commands: Commands,
    gun_scene: Res<GunSceneHandle>,
    settings: Res<Settings>,
    ads: Res<AdsState>,
    state: Res<State<AppState>>,
    cameras: Query<Entity, With<PlayerCamera>>,
    mut gun: Query<(Entity, &mut Transform), With<GunViewmodel>>,
) {
    let desired = settings.show_gun
        && matches!(
            *state.get(),
            AppState::Countdown | AppState::Resuming | AppState::Playing | AppState::Paused
        );
    let existing = !gun.is_empty();

    if desired && !existing {
        if let Ok(camera) = cameras.single() {
            spawn_model(&mut commands, &gun_scene, camera, &settings.gun);
        }
    } else if !desired && existing {
        for (entity, _) in &gun {
            commands.entity(entity).despawn();
        }
    } else if desired {
        let base_offset = gun_base_offset(&settings.gun);
        let base_scale = gun_base_scale(&settings.gun);
        let in_ads = ads.progress > 0.05 || ads.is_active;
        for (_, mut transform) in &mut gun {
            if !in_ads {
                transform.translation = base_offset;
            }
            transform.scale = base_scale;
        }
    }
}

/// Applies custom color, opacity, and left-hand culling to all mesh descendants of the
/// gun viewmodel once the GLTF scene finishes spawning and whenever `settings.gun` changes.
#[allow(clippy::too_many_arguments)]
fn sync_gun_appearance(
    mut commands: Commands,
    settings: Res<Settings>,
    guns: Query<Entity, With<GunViewmodel>>,
    children_query: Query<&Children>,
    mut mesh_mats: Query<
        (&mut MeshMaterial3d<StandardMaterial>, Option<&GunMaterialOverride>),
        With<Mesh3d>,
    >,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut last_applied: Local<Option<GunCfg>>,
) {
    if guns.is_empty() {
        *last_applied = None;
        return;
    }

    let cfg = settings.gun;
    let cfg_changed = *last_applied != Some(cfg);
    let mut attached_any = false;
    let mut has_overrides = false;

    for gun_root in &guns {
        for descendant in children_query.iter_descendants(gun_root) {
            let Ok((mut mat_comp, maybe_override)) = mesh_mats.get_mut(descendant) else {
                continue;
            };
            if let Some(ov) = maybe_override {
                has_overrides = true;
                if cfg_changed
                    && let Some(mut mat) = materials.get_mut(&ov.handle)
                {
                    *mat = build_gun_material(&ov.original, &cfg);
                }
            } else if let Some(original) = materials.get(&mat_comp.0).cloned() {
                let styled = build_gun_material(&original, &cfg);
                let handle = materials.add(styled);
                mat_comp.0 = handle.clone();
                commands
                    .entity(descendant)
                    .insert(GunMaterialOverride { original, handle });
                attached_any = true;
                has_overrides = true;
            }
        }
    }

    if has_overrides && (cfg_changed || attached_any) {
        *last_applied = Some(cfg);
    }
}

fn build_gun_material(original: &StandardMaterial, cfg: &GunCfg) -> StandardMaterial {
    let mut mat = original.clone();
    let opacity = cfg.opacity.clamp(0.10, 1.0);

    if cfg.use_custom_color {
        let [r, g, b] = cfg.color;
        let alpha_u8 = (opacity * 255.0).round().clamp(1.0, 255.0) as u8;
        mat.base_color_texture = None;
        mat.base_color = Color::srgba_u8(r, g, b, alpha_u8);
        mat.perceptual_roughness = mat.perceptual_roughness.clamp(0.24, 0.52);
        let lr = (r as f32 / 255.0) * 0.06;
        let lg = (g as f32 / 255.0) * 0.06;
        let lb = (b as f32 / 255.0) * 0.06;
        mat.emissive = LinearRgba::rgb(lr, lg, lb);
    } else {
        mat.base_color = mat.base_color.with_alpha(opacity);
    }

    mat.alpha_mode = if opacity >= 0.995 {
        AlphaMode::Opaque
    } else {
        AlphaMode::Blend
    };

    // Negative Z scale mirrors triangle winding on Left hand; invert cull face cleanly.
    if cfg.hand == GunHand::Left {
        mat.cull_mode = match original.cull_mode {
            Some(Face::Back) => Some(Face::Front),
            Some(Face::Front) => Some(Face::Back),
            None => None,
        };
    }

    mat
}
