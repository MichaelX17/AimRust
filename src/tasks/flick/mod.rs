//! Flick / Reaction: one short-lived target, respawning after a random delay.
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
    id: "flick",
    name: "Flick / Reaction",
    description: "Flick to targets that appear for 1.2 s",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: false,
    custom_scoring: false,
    auto_despawn_hitboxes: true,
};

pub fn plugin() -> impl Plugin {
    FlickPlugin
}

struct FlickPlugin;

impl Plugin for FlickPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<FlickRng>()
            .init_resource::<FlickState>()
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                (handle_removals, spawn_after_delay)
                    .chain()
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

fn random_position(rng: &mut FlickRng) -> Vec3 {
    Vec3::new(
        rng.gen_range(MIN_X, MAX_X),
        rng.gen_range(MIN_Y, MAX_Y),
        PLANE_Z,
    )
}

fn random_position_away_from(rng: &mut FlickRng, avoid: Vec3) -> Vec3 {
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
    position: Vec3,
) {
    let entity = spawn_sphere(
        commands,
        target_meshes,
        material,
        position,
        RADIUS,
        Some(LIFETIME),
    );
    commands.entity(entity).insert((
        FlickEntity,
        FlickTarget,
        ReactionTimer::new(),
    ));
}

#[allow(clippy::too_many_arguments)]
fn setup(
    mut commands: Commands,
    backboard: Res<BackboardAssets>,
    mut rng: ResMut<FlickRng>,
    mut state: ResMut<FlickState>,
    mut look: ResMut<PlayerLook>,
    mut cameras: Query<&mut Transform, With<PlayerCamera>>,
    targets: Query<Entity, With<FlickEntity>>,
) {
    for entity in &targets {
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
    commands.entity(wall).insert(FlickEntity);
    commands.entity(shadow).insert(FlickEntity);

    state.waiting = true;
    state.timer = rng.next_delay();
    state.last_position = None;
}

#[allow(clippy::too_many_arguments)]
fn handle_removals(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<FlickRng>,
    mut state: ResMut<FlickState>,
    mut hits: MessageReader<TargetHit>,
    mut expired: MessageReader<TargetExpired>,
    targets: Query<(Entity, &Transform), With<FlickTarget>>,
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
            state.last_position = Some(hit_pos);
            commands.entity(entity).despawn();
            handled = Some(entity);
        }
    }
    for event in expired.read() {
        if handled == Some(event.entity) {
            continue;
        }
        if let Ok((entity, transform)) = targets.get(event.entity) {
            state.last_position = Some(transform.translation);
            commands.entity(entity).despawn();
            handled = Some(entity);
        }
    }

    if handled.is_some() {
        state.waiting = true;
        state.timer = rng.next_delay();
    }
}

fn spawn_after_delay(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut rng: ResMut<FlickRng>,
    time: Res<Time>,
    mut state: ResMut<FlickState>,
) {
    if !state.waiting {
        return;
    }
    state.timer -= time.delta_secs();
    if state.timer > 0.0 {
        return;
    }

    let position = match state.last_position {
        Some(last) => random_position_away_from(&mut rng, last),
        None => random_position(&mut rng),
    };
    spawn_target(&mut commands, &target_meshes, &material, position);
    state.waiting = false;
}

fn cleanup(
    mut commands: Commands,
    entities: Query<Entity, With<FlickEntity>>,
    mut state: ResMut<FlickState>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
    state.waiting = false;
    state.timer = 0.0;
    state.last_position = None;
}
