use bevy::prelude::*;

use crate::core::hit::{Expired, GameplaySet, Target, TargetExpired, TargetHit};
use crate::core::state::AppState;
use crate::core::task_api::{
    ArenaKind, ScoringMode, SelectedTask, TaskInfo, task_playing, task_selected,
};
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_box, spawn_sphere};

pub const INFO: TaskInfo = TaskInfo {
    id: "sandbox",
    name: "Sandbox",
    description: "Test level for settings and hit detection",
    scoring: ScoringMode::Click,
    arena: ArenaKind::Default,
    is_sniper_mode: true,
    custom_scoring: false,
    auto_despawn_hitboxes: true,
};

const LIFETIME_SECS: f32 = 3.0;

#[derive(Component)]
struct SandboxEntity;

#[derive(Component)]
struct SandboxOscillating;

#[derive(Resource)]
struct SandboxRng(u64);

impl Default for SandboxRng {
    fn default() -> Self {
        Self(0x9E37_79B9_7F4A_7C15)
    }
}

impl SandboxRng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        ((x >> 40) as u32) as f32 / 16_777_216.0
    }
}

pub fn plugin() -> impl Plugin {
    SandboxPlugin
}

struct SandboxPlugin;

impl Plugin for SandboxPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SandboxRng>()
            .add_systems(Startup, ensure_selected)
            .add_systems(
                OnEnter(AppState::Countdown),
                setup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                OnEnter(AppState::Results),
                cleanup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                OnEnter(AppState::Menu),
                cleanup.run_if(task_selected(INFO.id)),
            )
            .add_systems(
                Update,
                (oscillate, handle_hits, handle_expired)
                    .in_set(GameplaySet::Scoring)
                    .run_if(task_playing(INFO.id)),
            );
    }
}

fn ensure_selected(mut selected: ResMut<SelectedTask>) {
    if selected.0.is_empty() {
        selected.0 = INFO.id;
    }
}

fn setup(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    existing: Query<Entity, With<SandboxEntity>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    for (pos, radius) in [
        (Vec3::new(-3.0, 1.2, -8.0), 0.15),
        (Vec3::new(0.0, 2.4, -14.0), 0.3),
        (Vec3::new(3.0, 1.0, -20.0), 0.5),
    ] {
        let entity = spawn_sphere(&mut commands, &target_meshes, &material, pos, radius, None);
        commands.entity(entity).insert(SandboxEntity);
    }

    for pos in [Vec3::new(1.8, 1.8, -10.0), Vec3::new(-2.2, 2.2, -18.0)] {
        let entity = spawn_box(
            &mut commands,
            &target_meshes,
            &material,
            pos,
            Vec3::splat(0.3),
            None,
        );
        commands.entity(entity).insert(SandboxEntity);
    }

    let oscillator = spawn_sphere(
        &mut commands,
        &target_meshes,
        &material,
        Vec3::new(0.0, 1.7, -12.0),
        0.3,
        None,
    );
    commands
        .entity(oscillator)
        .insert((SandboxEntity, SandboxOscillating));

    let expiring = spawn_sphere(
        &mut commands,
        &target_meshes,
        &material,
        Vec3::new(-2.0, 1.5, -15.0),
        0.3,
        Some(LIFETIME_SECS),
    );
    commands.entity(expiring).insert(SandboxEntity);
}

fn cleanup(mut commands: Commands, entities: Query<Entity, With<SandboxEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

fn oscillate(time: Res<Time>, mut targets: Query<&mut Transform, With<SandboxOscillating>>) {
    let x = (time.elapsed_secs() * 2.0).sin() * 4.0;
    for mut transform in &mut targets {
        transform.translation.x = x;
    }
}

fn random_position(transform: &mut Transform, rng: &mut SandboxRng) {
    let old = transform.translation;
    let mut fallback = old;
    let mut best_distance = -1.0;
    for _ in 0..8 {
        let candidate = Vec3::new(
            -6.0 + rng.next_f32() * 12.0,
            0.8 + rng.next_f32() * 3.2,
            old.z,
        );
        let distance = candidate.distance(old);
        if distance > 1.0 {
            transform.translation = candidate;
            return;
        }
        if distance > best_distance {
            best_distance = distance;
            fallback = candidate;
        }
    }
    transform.translation = fallback;
}

fn handle_hits(
    mut hits: MessageReader<TargetHit>,
    mut rng: ResMut<SandboxRng>,
    mut transforms: Query<&mut Transform, With<Target>>,
) {
    for hit in hits.read() {
        if let Ok(mut transform) = transforms.get_mut(hit.entity) {
            random_position(&mut transform, &mut rng);
        }
    }
}

fn handle_expired(
    mut expired: MessageReader<TargetExpired>,
    mut commands: Commands,
    mut rng: ResMut<SandboxRng>,
    mut targets: Query<(&mut Target, &mut Transform)>,
) {
    for event in expired.read() {
        if let Ok((mut target, mut transform)) = targets.get_mut(event.entity) {
            target.lifetime = Some(LIFETIME_SECS);
            random_position(&mut transform, &mut rng);
            commands.entity(event.entity).remove::<Expired>();
        }
    }
}
