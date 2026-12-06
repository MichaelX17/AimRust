//! Tracking Shoot: moving target with a 4 s lifetime; hit or expiry respawns it.
//! Follows the standard AimRust Default arena and target visual conventions.

pub mod types;

use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::hit::{GameplaySet, TargetExpired, TargetHit};
use crate::core::hit_zone::ReactionTimer;
use crate::core::input::PlayerLook;
use crate::core::state::AppState;
use crate::core::task_api::{ArenaKind, ScoringMode, TaskInfo, task_playing, task_selected};
use crate::props::environment::{BackboardAssets, spawn_backboard_wall};
use crate::props::particles::spawn_pop_burst;
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};
use types::*;

pub const INFO: TaskInfo = TaskInfo {
    id: "tracking_shoot",
    name: "Tracking: Shoot",
    description: "Track and shoot a short-lived moving target",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: false,
    auto_despawn_hitboxes: true,
};

pub fn plugin() -> impl Plugin {
    TrackingShootPlugin
}

struct TrackingShootPlugin;

impl Plugin for TrackingShootPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TrackingShootRng>()
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                movement
                    .before(GameplaySet::Hitscan)
                    .run_if(task_playing(INFO.id)),
            )
            .add_systems(
                Update,
                respawn_on_events
                    .in_set(GameplaySet::Scoring)
                    .run_if(task_playing(INFO.id)),
            )
            .add_systems(
                OnEnter(AppState::Results),
                cleanup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                OnEnter(AppState::Menu),
                cleanup.run_if(task_selected(INFO.id)),
            );
    }
}

fn random_position(rng: &mut TrackingShootRng) -> Vec3 {
    Vec3::new(
        rng.gen_range(MIN_X, MAX_X),
        rng.gen_range(MIN_Y, MAX_Y),
        PLANE_Z,
    )
}

fn random_position_away_from(rng: &mut TrackingShootRng, avoid: Vec3) -> Vec3 {
    let mut fallback = random_position(rng);
    let mut fallback_distance = f32::MIN;

    for _ in 0..RESPAWN_ATTEMPTS {
        let candidate = random_position(rng);
        let distance = candidate.distance(avoid);
        if distance >= MIN_RESPAWN_DISTANCE {
            return candidate;
        }
        if distance > fallback_distance {
            fallback_distance = distance;
            fallback = candidate;
        }
    }
    fallback
}

fn spawn_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    rng: &mut TrackingShootRng,
    position: Vec3,
) {
    let direction = rng.next_direction() * SPEED;
    let change_in = rng.gen_range(MIN_CHANGE, MAX_CHANGE);

    let entity = spawn_sphere(
        commands,
        target_meshes,
        material,
        position,
        RADIUS,
        Some(LIFETIME),
    );
    commands.entity(entity).insert((
        TrackingShootEntity,
        TrackingShootTarget,
        ReactionTimer::new(),
        TrackingShoot {
            velocity: direction,
            target_velocity: direction,
            change_in,
        },
    ));
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    backboard: Res<BackboardAssets>,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<TrackingShootRng>,
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
    existing: Query<Entity, With<TrackingShootEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    *look = PlayerLook::default();
    if let Ok(mut cam_t) = cameras.single_mut() {
        cam_t.translation = Vec3::new(0.0, 1.7, 0.0);
        cam_t.rotation = Quat::IDENTITY;
    }

    let (wall, shadow) = spawn_backboard_wall(
        &mut commands,
        &backboard,
        WALL_WIDTH,
        WALL_HEIGHT,
        WALL_DEPTH,
        WALL_Z,
    );
    commands.entity(wall).insert(TrackingShootEntity);
    commands.entity(shadow).insert(TrackingShootEntity);

    let position = random_position(&mut rng);
    spawn_target(&mut commands, &target_meshes, &material, &mut rng, position);
}

fn movement(
    time: Res<Time>,
    mut rng: ResMut<TrackingShootRng>,
    mut targets: Query<(&mut Transform, &mut TrackingShoot), With<TrackingShootTarget>>,
) {
    let dt = time.delta_secs();

    for (mut transform, mut target) in &mut targets {
        target.change_in -= dt;
        if target.change_in <= 0.0 {
            target.target_velocity = rng.next_direction() * SPEED;
            target.change_in = rng.gen_range(MIN_CHANGE, MAX_CHANGE);
        }

        let alpha = (dt * STEER_RATE).min(1.0);
        target.velocity = target.velocity.lerp(target.target_velocity, alpha);

        let mut position = transform.translation;
        position.x += target.velocity.x * dt;
        position.y += target.velocity.y * dt;

        if position.x < MIN_X {
            position.x = MIN_X;
            target.velocity.x = target.velocity.x.abs();
            target.target_velocity.x = target.target_velocity.x.abs();
        } else if position.x > MAX_X {
            position.x = MAX_X;
            target.velocity.x = -target.velocity.x.abs();
            target.target_velocity.x = -target.target_velocity.x.abs();
        }

        if position.y < MIN_Y {
            position.y = MIN_Y;
            target.velocity.y = target.velocity.y.abs();
            target.target_velocity.y = target.target_velocity.y.abs();
        } else if position.y > MAX_Y {
            position.y = MAX_Y;
            target.velocity.y = -target.velocity.y.abs();
            target.target_velocity.y = -target.target_velocity.y.abs();
        }

        position.z = PLANE_Z;
        transform.translation = position;
    }
}

fn respawn_on_events(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<TrackingShootRng>,
    mut hits: MessageReader<TargetHit>,
    mut expired: MessageReader<TargetExpired>,
    targets: Query<(Entity, &Transform), With<TrackingShootTarget>>,
) {
    let mut handled: Option<Entity> = None;

    for hit in hits.read() {
        if let Ok((entity, transform)) = targets.get(hit.entity) {
            let hit_pos = transform.translation;
            let velocities = std::array::from_fn::<_, 6, _>(|_| {
                Vec3::new(
                    rng.gen_range(-1.8, 1.8),
                    rng.gen_range(-1.0, 2.0),
                    rng.gen_range(0.2, 1.8),
                )
            });
            spawn_pop_burst(
                &mut commands,
                &target_meshes,
                &material.0,
                hit_pos,
                0.03,
                0.14,
                velocities,
            );
            let position = random_position_away_from(&mut rng, hit_pos);
            commands.entity(entity).despawn();
            spawn_target(&mut commands, &target_meshes, &material, &mut rng, position);
            handled = Some(entity);
        }
    }

    for event in expired.read() {
        if handled == Some(event.entity) {
            continue;
        }
        if let Ok((entity, transform)) = targets.get(event.entity) {
            let position = random_position_away_from(&mut rng, transform.translation);
            commands.entity(entity).despawn();
            spawn_target(&mut commands, &target_meshes, &material, &mut rng, position);
        }
    }
}

fn cleanup(mut commands: Commands, entities: Query<Entity, With<TrackingShootEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}
