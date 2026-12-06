//! Portal target spawning helpers for VCT NA - TenZ.

use bevy::prelude::*;

use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_sphere};
use crate::world::tenz_corridor_arena::SPAWN_Z;

use super::types::*;

/// Samples an `(X, Y)` coordinate inside the far neon portal separated from `avoid`.
pub fn sample_portal_xy(rng: &mut TenZRng, avoid: &[Vec2]) -> Vec2 {
    const MIN_SEP_SQ: f32 = MIN_PORTAL_SEP * MIN_PORTAL_SEP;
    let mut best = Vec2::ZERO;
    let mut best_sep_sq = -1.0f32;

    for _ in 0..36 {
        let cand = Vec2::new(
            rng.gen_range(-SPAWN_X_HALF, SPAWN_X_HALF),
            rng.gen_range(SPAWN_Y_MIN, SPAWN_Y_MAX),
        );
        let mut sep_sq = f32::INFINITY;
        for &p in avoid {
            let d2 = cand.distance_squared(p);
            if d2 < sep_sq {
                sep_sq = d2;
                if sep_sq <= best_sep_sq {
                    break;
                }
            }
        }
        if sep_sq >= MIN_SEP_SQ {
            return cand;
        }
        if sep_sq > best_sep_sq {
            best_sep_sq = sep_sq;
            best = cand;
        }
    }
    best
}

pub fn spawn_orb(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    xy: Vec2,
    speed: f32,
) {
    let pos = Vec3::new(xy.x, xy.y, SPAWN_Z);
    let entity = spawn_sphere(commands, target_meshes, material, pos, TARGET_RADIUS, None);
    commands.entity(entity).insert((TenZEntity, TenZTarget { speed }));
}
