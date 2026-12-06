//! Pooled GPU-instanced pop burst particles for zero mid-round entity spawn/despawn churn.

use bevy::prelude::*;

use crate::core::state::AppState;
use crate::props::targets::{TargetMaterial, TargetMeshes};

const POOL_SIZE: usize = 64;

#[derive(Component)]
pub struct PopParticle {
    active: bool,
    velocity: Vec3,
    base_scale: f32,
    timer: Timer,
}

#[derive(Resource, Default)]
struct PopParticlePool {
    entities: Vec<Entity>,
    cursor: usize,
}

pub struct ParticlesPlugin;

impl Plugin for ParticlesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PopParticlePool>()
            .add_systems(PostStartup, init_particle_pool)
            .add_systems(
                Update,
                update_pop_particles.run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnEnter(AppState::Countdown), hide_pop_particles)
            .add_systems(OnEnter(AppState::Results), hide_pop_particles)
            .add_systems(OnEnter(AppState::Menu), hide_pop_particles);
    }
}

fn init_particle_pool(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    target_mat: Res<TargetMaterial>,
    mut pool: ResMut<PopParticlePool>,
) {
    pool.entities.reserve(POOL_SIZE);
    for _ in 0..POOL_SIZE {
        let mut timer = Timer::from_seconds(0.1, TimerMode::Once);
        timer.tick(std::time::Duration::from_secs(1));
        let entity = commands
            .spawn((
                Mesh3d(target_meshes.particle_sphere.clone()),
                MeshMaterial3d(target_mat.0.clone()),
                Transform::default(),
                Visibility::Hidden,
                PopParticle {
                    active: false,
                    velocity: Vec3::ZERO,
                    base_scale: 0.0,
                    timer,
                },
            ))
            .id();
        pool.entities.push(entity);
    }
}

/// Recycles `N` pooled shrinking particle spheres without spawning or despawning ECS entities.
pub fn spawn_pop_burst<const N: usize>(
    commands: &mut Commands,
    _target_meshes: &TargetMeshes,
    material: &Handle<StandardMaterial>,
    center: Vec3,
    radius: f32,
    lifetime_secs: f32,
    velocities: [Vec3; N],
) {
    let mat = material.clone();
    commands.queue(move |world: &mut World| {
        let Some(mut pool) = world.get_resource_mut::<PopParticlePool>() else {
            return;
        };
        let len = pool.entities.len();
        if len == 0 {
            return;
        }
        let mut chosen = [Entity::PLACEHOLDER; N];
        for slot in &mut chosen {
            *slot = pool.entities[pool.cursor % len];
            pool.cursor = (pool.cursor + 1) % len;
        }

        for (entity, velocity) in chosen.into_iter().zip(velocities) {
            if let Ok(mut entity_mut) = world.get_entity_mut(entity) {
                if let Some(mut transform) = entity_mut.get_mut::<Transform>() {
                    transform.translation = center;
                    transform.scale = Vec3::splat(radius);
                }
                if let Some(mut mesh_mat) = entity_mut.get_mut::<MeshMaterial3d<StandardMaterial>>()
                    && mesh_mat.0 != mat
                {
                    mesh_mat.0 = mat.clone();
                }
                if let Some(mut vis) = entity_mut.get_mut::<Visibility>() {
                    *vis = Visibility::Inherited;
                }
                if let Some(mut particle) = entity_mut.get_mut::<PopParticle>() {
                    particle.active = true;
                    particle.velocity = velocity;
                    particle.base_scale = radius;
                    particle.timer = Timer::from_seconds(lifetime_secs, TimerMode::Once);
                }
            }
        }
    });
}

fn update_pop_particles(
    time: Res<Time>,
    mut particles: Query<(&mut Transform, &mut Visibility, &mut PopParticle)>,
) {
    let delta = time.delta();
    let dt = time.delta_secs();
    for (mut transform, mut visibility, mut particle) in &mut particles {
        if !particle.active {
            continue;
        }
        particle.timer.tick(delta);
        if particle.timer.is_finished() {
            particle.active = false;
            *visibility = Visibility::Hidden;
        } else {
            transform.translation += particle.velocity * dt;
            let frac = 1.0 - particle.timer.fraction();
            transform.scale = Vec3::splat(particle.base_scale * frac);
        }
    }
}

fn hide_pop_particles(mut particles: Query<(&mut Visibility, &mut PopParticle)>) {
    for (mut visibility, mut particle) in &mut particles {
        if particle.active {
            particle.active = false;
            *visibility = Visibility::Hidden;
        }
    }
}
