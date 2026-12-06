//! Target spawners for Phases 1..=3 of the SuperFlicks tower gauntlet.

use bevy::prelude::*;

use crate::props::targets::{TargetMaterial, TargetMeshes, spawn_capsule_target, spawn_sphere};
use crate::world::superflicks_arena::{LEVEL_Y, LEVEL1_LEDGE_RADIUS, LEVEL1_LEDGE_YS};

use super::types::*;

#[derive(Clone, Copy)]
struct OrbSpec {
    floor_y: f32,
    dist_min: f32,
    dist_max: f32,
    y_min: f32,
    y_max: f32,
    yaw_half: f32,
    min_sep: f32,
    radius: f32,
}

fn orb_spec(phase: usize) -> OrbSpec {
    match phase {
        1 => OrbSpec {
            floor_y: LEVEL_Y[1],
            dist_min: PHASE2_DIST_MIN,
            dist_max: PHASE2_DIST_MAX,
            y_min: PHASE2_Y_MIN,
            y_max: PHASE2_Y_MAX,
            yaw_half: PHASE2_YAW_HALF_DEG.to_radians(),
            min_sep: PHASE2_MIN_SEP,
            radius: PHASE2_RADIUS,
        },
        _ => OrbSpec {
            floor_y: LEVEL_Y[2],
            dist_min: PHASE3_DIST_MIN,
            dist_max: PHASE3_DIST_MAX,
            y_min: PHASE3_Y_MIN,
            y_max: PHASE3_Y_MAX,
            yaw_half: PHASE3_YAW_HALF_DEG.to_radians(),
            min_sep: PHASE3_MIN_SEP,
            radius: PHASE3_RADIUS,
        },
    }
}

/// Spawns the initial target wave for the specified phase (`0..=3`).
pub fn spawn_phase_targets(
    phase: usize,
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    state: &mut SuperFlicksState,
    rng: &mut SuperFlicksRng,
) {
    match phase {
        0 => {
            let mut occupied = [Vec3::ZERO; PHASE1_TARGET_COUNT];
            for tier in 0..PHASE1_TARGET_COUNT {
                let pos = spawn_phase1_bot(
                    commands,
                    target_meshes,
                    material,
                    rng,
                    tier,
                    &occupied[..tier],
                );
                state.phase1_last_pos[tier] = Some(pos);
                occupied[tier] = pos;
            }
        }
        1 | 2 => {
            let count = if phase == 1 {
                PHASE2_TARGET_COUNT
            } else {
                PHASE3_TARGET_COUNT
            };
            let mut occupied = [Vec3::ZERO; PHASE3_TARGET_COUNT];
            for i in 0..count {
                let pos = spawn_phase2_or_3_orb(
                    phase,
                    commands,
                    target_meshes,
                    material,
                    rng,
                    &occupied[..i],
                );
                occupied[i] = pos;
            }
        }
        _ => {
            state.phase4_launch_timer = 0.0;
        }
    }
}

/// Spawns a single replacement target for Phases 2..=3.
pub fn spawn_replacement_target(
    phase: usize,
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    rng: &mut SuperFlicksRng,
    occupied: &[Vec3],
    vacated: Vec3,
) {
    let mut avoid = [Vec3::ZERO; PHASE3_TARGET_COUNT + 2];
    let n = occupied.len().min(PHASE3_TARGET_COUNT + 1);
    avoid[..n].copy_from_slice(&occupied[..n]);
    avoid[n] = vacated;

    if phase == 1 || phase == 2 {
        spawn_phase2_or_3_orb(phase, commands, target_meshes, material, rng, &avoid[..=n]);
    }
}

/// Spawns a Phase 1 fast strafing capsule bot on `LEVEL1_LEDGE_YS[tier]`.
pub fn spawn_phase1_bot(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    rng: &mut SuperFlicksRng,
    tier: usize,
    avoid: &[Vec3],
) -> Vec3 {
    let tier_idx = tier.min(LEVEL1_LEDGE_YS.len() - 1);
    let ledge_y = LEVEL1_LEDGE_YS[tier_idx];
    let half_arc = PHASE1_LEDGE_HALF_DEGS[tier_idx].to_radians();
    let min_sep = LEVEL1_LEDGE_RADIUS * PHASE1_MIN_ANGLE_SEP;
    let min_sep_sq = min_sep * min_sep;

    let mut best_angle = 0.0f32;
    let mut best_sep_sq = -1.0f32;

    for _ in 0..48 {
        let cand_angle = rng.gen_range(-half_arc, half_arc);
        let cand_pos = cylindrical_pos(LEVEL1_LEDGE_RADIUS, cand_angle, ledge_y);
        let min_dist_sq = min_distance_sq(cand_pos, avoid, best_sep_sq);
        if min_dist_sq >= min_sep_sq {
            best_angle = cand_angle;
            break;
        }
        if min_dist_sq > best_sep_sq {
            best_sep_sq = min_dist_sq;
            best_angle = cand_angle;
        }
    }

    let pos = cylindrical_pos(LEVEL1_LEDGE_RADIUS, best_angle, ledge_y);
    let speed = rng.gen_range(PHASE1_ANGULAR_SPEED_MIN, PHASE1_ANGULAR_SPEED_MAX) * rng.gen_sign();
    let hold = rng.gen_range(PHASE1_STRAFE_HOLD_MIN, PHASE1_STRAFE_HOLD_MAX);

    let root = spawn_capsule_target(commands, target_meshes, material.0.clone(), pos);
    commands.entity(root).insert((
        Transform::from_translation(pos).looking_at(Vec3::new(0.0, ledge_y, 0.0), Vec3::Y),
        SuperFlicksEntity,
        SuperFlicksTarget {
            phase: 0,
            hit_offset_y: 0.95,
        },
        LedgeStrafe {
            tier: tier_idx,
            angle: best_angle,
            angular_vel: speed,
            half_arc,
            change_timer: hold,
        },
    ));
    pos
}

/// Spawns one orb target for Phase 2 (fast sweeping) or Phase 3 (well-spaced static micro).
fn spawn_phase2_or_3_orb(
    phase: usize,
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    rng: &mut SuperFlicksRng,
    avoid: &[Vec3],
) -> Vec3 {
    let spec = orb_spec(phase);
    let (dist, angle, y) = sample_orb_coords(rng, spec, avoid);
    let pos = cylindrical_pos(dist, angle, y);

    let entity = spawn_sphere(commands, target_meshes, material, pos, spec.radius, None);
    let mut ecmd = commands.entity(entity);
    ecmd.insert((
        SuperFlicksEntity,
        SuperFlicksTarget {
            phase,
            hit_offset_y: 0.0,
        },
    ));

    if phase == 1 {
        ecmd.insert(OrbSweep {
            radius: dist,
            angle,
            y,
            angular_vel: rng.gen_range(PHASE2_ANGULAR_SPEED_MIN, PHASE2_ANGULAR_SPEED_MAX)
                * rng.gen_sign(),
            vertical_vel: rng.gen_range(PHASE2_VERTICAL_SPEED_MIN, PHASE2_VERTICAL_SPEED_MAX)
                * rng.gen_sign(),
            yaw_limit: spec.yaw_half,
            y_min: spec.floor_y + spec.y_min,
            y_max: spec.floor_y + spec.y_max,
            change_timer: rng.gen_range(PHASE2_HOLD_MIN, PHASE2_HOLD_MAX),
        });
    }

    pos
}

fn sample_orb_coords(rng: &mut SuperFlicksRng, spec: OrbSpec, avoid: &[Vec3]) -> (f32, f32, f32) {
    let min_sep_sq = spec.min_sep * spec.min_sep;
    let mut best = (spec.dist_min, 0.0f32, spec.floor_y + spec.y_min);
    let mut best_sep_sq = -1.0f32;
    for _ in 0..80 {
        let d = rng.gen_range(spec.dist_min, spec.dist_max);
        let a = rng.gen_range(-spec.yaw_half, spec.yaw_half);
        let y = spec.floor_y + rng.gen_range(spec.y_min, spec.y_max);
        let sep_sq = min_distance_sq(cylindrical_pos(d, a, y), avoid, best_sep_sq);
        if sep_sq >= min_sep_sq {
            return (d, a, y);
        }
        if sep_sq > best_sep_sq {
            best_sep_sq = sep_sq;
            best = (d, a, y);
        }
    }
    best
}

pub fn cylindrical_pos(radius: f32, angle: f32, y: f32) -> Vec3 {
    let (sa, ca) = angle.sin_cos();
    Vec3::new(radius * sa, y, -radius * ca)
}

fn min_distance_sq(candidate: Vec3, points: &[Vec3], cutoff_sq: f32) -> f32 {
    let mut min_sq = f32::INFINITY;
    for &p in points {
        let d2 = candidate.distance_squared(p);
        if d2 < min_sq {
            min_sq = d2;
            if min_sq <= cutoff_sq {
                break;
            }
        }
    }
    min_sq
}
