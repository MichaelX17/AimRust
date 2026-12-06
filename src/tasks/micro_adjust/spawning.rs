//! Target placement and entity spawning helpers for Micro Adjust.

use bevy::prelude::*;

use crate::core::hit_zone::ReactionTimer;
use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};

use super::types::*;

pub fn pick_target_coords(existing: &[Vec2], rng: &mut MicroAdjustRng) -> Vec2 {
    if existing.is_empty() {
        return Vec2::new(
            rng.gen_range(X_MIN * 0.75, X_MAX * 0.75),
            rng.gen_range(Y_MIN + 0.25, Y_MAX - 0.25),
        );
    }

    let max_sep = if rng.gen_f32() < 0.75 {
        MICRO_MAX_SEPARATION
    } else {
        WIDE_MAX_SEPARATION
    };

    let anchor = existing[0];
    let min_sep_sq = MIN_SEPARATION * MIN_SEPARATION;
    let max_sep_sq = max_sep * max_sep;
    let mut best = Vec2::new(0.0, 1.7);
    let mut best_score = -1.0f32;

    for _ in 0..60 {
        let angle = rng.gen_range(0.0, std::f32::consts::TAU);
        let dist = rng.gen_range(MIN_SEPARATION, max_sep);
        let (sin_a, cos_a) = angle.sin_cos();
        let cand = Vec2::new(
            (anchor.x + cos_a * dist).clamp(X_MIN, X_MAX),
            (anchor.y + sin_a * dist).clamp(Y_MIN, Y_MAX),
        );

        let mut min_dist_sq = f32::INFINITY;
        for &other in existing {
            let d2 = cand.distance_squared(other);
            if d2 < min_dist_sq {
                min_dist_sq = d2;
            }
        }

        if min_dist_sq >= min_sep_sq && min_dist_sq <= max_sep_sq {
            return cand;
        }

        let min_dist = min_dist_sq.sqrt();
        let score = if min_dist < MIN_SEPARATION {
            min_dist / MIN_SEPARATION
        } else {
            (10.0 - min_dist).max(0.0)
        };
        if score > best_score {
            best_score = score;
            best = cand;
        }
    }

    best
}

pub fn spawn_single_target(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    coords: Vec2,
) -> Entity {
    let target_pos = Vec3::new(coords.x, coords.y, TARGET_Z);
    let entity = spawn_sphere(
        commands,
        target_meshes,
        material,
        target_pos,
        TARGET_RADIUS,
        None,
    );
    commands
        .entity(entity)
        .insert((MicroAdjustTarget, ReactionTimer::new(), MicroAdjustEntity));
    entity
}
