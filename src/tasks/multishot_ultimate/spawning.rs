use bevy::prelude::*;

use crate::core::hit_zone::ReactionTimer;
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};

use super::types::*;

pub fn spawn_single_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    pos: Vec3,
    rng: &mut UltimateRng,
) -> Entity {
    let (max_radius, lifetime_sec) = sample_target_size(rng);
    let entity = spawn_sphere(commands, target_meshes, material, pos, SPAWN_RADIUS, None);
    commands.entity(entity).insert((
        MultishotTarget {
            lifetime: Timer::from_seconds(lifetime_sec, TimerMode::Once),
            max_radius,
            current_radius: SPAWN_RADIUS,
        },
        ReactionTimer::new(),
        MultishotUltimateEntity,
    ));
    entity
}

pub fn sample_candidate_pos(rng: &mut UltimateRng) -> Vec3 {
    // Play area directly in front of the backboard wall (WALL_Z = -17.5, width 24m, height 8.5m):
    // Horizontal X: -8.0 to +8.0 (~53 deg flick spread with generous wall margins)
    // Vertical Y: 1.3 to 6.4 (below eye level up to upper wall, clear of floor & top edge)
    // Depth Z: -16.4 to -15.4 (floating just in front of the wall without clipping)
    let x = rng.gen_range(-8.0, 8.0);
    let y = rng.gen_range(1.3, 6.4);
    let z = rng.gen_range(-16.4, -15.4);

    Vec3::new(x, y, z)
}

pub fn pick_separated_pos(existing: &[Vec3], rng: &mut UltimateRng) -> Vec3 {
    const MIN_SEP_SQ: f32 = MIN_TARGET_SEPARATION * MIN_TARGET_SEPARATION;
    let mut best_pos = Vec3::new(0.0, 2.5, -16.0);
    let mut max_min_dist_sq = -1.0f32;

    for _ in 0..30 {
        let candidate = sample_candidate_pos(rng);
        if existing.is_empty() {
            return candidate;
        }

        let mut min_dist_sq = f32::INFINITY;
        for &ex in existing {
            let d2 = candidate.distance_squared(ex);
            if d2 < min_dist_sq {
                min_dist_sq = d2;
                if min_dist_sq <= max_min_dist_sq {
                    break;
                }
            }
        }

        if min_dist_sq >= MIN_SEP_SQ {
            return candidate;
        }

        if min_dist_sq > max_min_dist_sq {
            max_min_dist_sq = min_dist_sq;
            best_pos = candidate;
        }
    }

    best_pos
}

/// Samples `(peak_radius, total_lifetime_secs)` for Multishot Ultimate targets.
pub fn sample_target_size(rng: &mut UltimateRng) -> (f32, f32) {
    let roll = rng.gen_f32();
    if roll < 0.35 {
        // Small: peak radius 0.38m (~2.7 deg diameter), 5.0s lifetime
        (0.38, 5.0)
    } else if roll < 0.75 {
        // Medium: peak radius 0.48m (~3.4 deg diameter), 5.0s lifetime
        (0.48, 5.0)
    } else {
        // Large: peak radius 0.60m (~4.3 deg diameter), 5.0s lifetime
        (0.60, 5.0)
    }
}
