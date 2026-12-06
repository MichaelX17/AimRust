//! Movement systems for Phase 1 fast ledge-strafing bots (with infinite per-line respawn),
//! Phase 2 wide-range sweeping orbs, and hit pop burst helper.

use bevy::prelude::*;

use crate::props::particles::spawn_pop_burst;
use crate::props::targets::{TargetMaterial, TargetMeshes};
use crate::world::superflicks_arena::{LEVEL1_LEDGE_RADIUS, LEVEL1_LEDGE_YS};

use super::spawning::{cylindrical_pos, spawn_phase1_bot};
use super::types::*;

pub fn move_phase1_bots(
    time: Res<Time>,
    mut state: ResMut<SuperFlicksState>,
    mut rng: ResMut<SuperFlicksRng>,
    mut bots: Query<(&mut Transform, &mut LedgeStrafe)>,
) {
    if state.active_phase != 0 || state.elevator_moving {
        return;
    }

    let dt = time.delta_secs();
    for (mut transform, mut strafe) in &mut bots {
        strafe.change_timer -= dt;
        if strafe.change_timer <= 0.0 {
            let speed = rng.gen_range(PHASE1_ANGULAR_SPEED_MIN, PHASE1_ANGULAR_SPEED_MAX);
            strafe.angular_vel = speed * rng.gen_sign();
            strafe.change_timer = rng.gen_range(PHASE1_STRAFE_HOLD_MIN, PHASE1_STRAFE_HOLD_MAX);
        }

        strafe.angle += strafe.angular_vel * dt;
        if strafe.angle < -strafe.half_arc {
            strafe.angle = -strafe.half_arc;
            strafe.angular_vel = strafe.angular_vel.abs();
        } else if strafe.angle > strafe.half_arc {
            strafe.angle = strafe.half_arc;
            strafe.angular_vel = -strafe.angular_vel.abs();
        }

        let tier = strafe.tier.min(LEVEL1_LEDGE_YS.len() - 1);
        let ledge_y = LEVEL1_LEDGE_YS[tier];
        let pos = cylindrical_pos(LEVEL1_LEDGE_RADIUS, strafe.angle, ledge_y);
        transform.translation = pos;
        transform.rotation = Quat::from_rotation_y(std::f32::consts::PI - strafe.angle);
        state.phase1_last_pos[tier] = Some(pos);
    }
}

/// Guarantees infinite, instant respawns on every Level 1 line with zero per-frame heap allocations.
pub fn maintain_phase1_lines(
    mut commands: Commands,
    target_meshes: Res<TargetMeshes>,
    material: Res<TargetMaterial>,
    mut state: ResMut<SuperFlicksState>,
    mut rng: ResMut<SuperFlicksRng>,
    bots: Query<(&Transform, &LedgeStrafe)>,
) {
    if state.active_phase != 0 || !state.phase_spawned || state.elevator_moving {
        return;
    }

    let mut present = [false; PHASE1_TARGET_COUNT];
    let mut occupied = [Vec3::ZERO; PHASE1_TARGET_COUNT + 1];
    let mut occupied_len = 0usize;

    for (tr, strafe) in &bots {
        if strafe.tier < PHASE1_TARGET_COUNT {
            present[strafe.tier] = true;
        }
        if occupied_len < PHASE1_TARGET_COUNT {
            occupied[occupied_len] = tr.translation;
            occupied_len += 1;
        }
    }

    if present.iter().all(|&has_bot| has_bot) {
        return;
    }

    for (tier, &has_bot) in present.iter().enumerate() {
        if has_bot {
            continue;
        }

        let mut avoid_len = occupied_len;
        if let Some(vacated) = state.phase1_last_pos[tier] {
            spawn_pop_particles(
                &mut commands,
                &target_meshes,
                &material,
                vacated + Vec3::Y * 0.95,
                &mut rng,
            );
            occupied[avoid_len] = vacated;
            avoid_len += 1;
        }

        let new_pos = spawn_phase1_bot(
            &mut commands,
            &target_meshes,
            &material,
            &mut rng,
            tier,
            &occupied[..avoid_len],
        );
        state.phase1_last_pos[tier] = Some(new_pos);
        if occupied_len < PHASE1_TARGET_COUNT {
            occupied[occupied_len] = new_pos;
            occupied_len += 1;
        }
    }
}

pub fn move_phase2_orbs(
    time: Res<Time>,
    state: Res<SuperFlicksState>,
    mut rng: ResMut<SuperFlicksRng>,
    mut orbs: Query<(&mut Transform, &mut OrbSweep)>,
) {
    if state.active_phase != 1 {
        return;
    }
    let dt = time.delta_secs();
    for (mut transform, mut sweep) in &mut orbs {
        sweep.change_timer -= dt;
        if sweep.change_timer <= 0.0 {
            sweep.angular_vel =
                rng.gen_range(PHASE2_ANGULAR_SPEED_MIN, PHASE2_ANGULAR_SPEED_MAX) * rng.gen_sign();
            sweep.vertical_vel = rng.gen_range(PHASE2_VERTICAL_SPEED_MIN, PHASE2_VERTICAL_SPEED_MAX)
                * rng.gen_sign();
            sweep.change_timer = rng.gen_range(PHASE2_HOLD_MIN, PHASE2_HOLD_MAX);
        }

        sweep.angle += sweep.angular_vel * dt;
        if sweep.angle < -sweep.yaw_limit {
            sweep.angle = -sweep.yaw_limit;
            sweep.angular_vel = sweep.angular_vel.abs();
        } else if sweep.angle > sweep.yaw_limit {
            sweep.angle = sweep.yaw_limit;
            sweep.angular_vel = -sweep.angular_vel.abs();
        }

        sweep.y += sweep.vertical_vel * dt;
        if sweep.y < sweep.y_min {
            sweep.y = sweep.y_min;
            sweep.vertical_vel = sweep.vertical_vel.abs();
        } else if sweep.y > sweep.y_max {
            sweep.y = sweep.y_max;
            sweep.vertical_vel = -sweep.vertical_vel.abs();
        }

        transform.translation = cylindrical_pos(sweep.radius, sweep.angle, sweep.y);
    }
}

/// Spawns 6 small pop particles tinted by `TargetMaterial` at a destroyed target's center.
pub fn spawn_pop_particles(
    commands: &mut Commands,
    target_meshes: &TargetMeshes,
    material: &TargetMaterial,
    pos: Vec3,
    rng: &mut SuperFlicksRng,
) {
    let velocities = std::array::from_fn::<_, 6, _>(|_| {
        Vec3::new(
            rng.gen_range(-2.1, 2.1),
            rng.gen_range(-1.2, 2.3),
            rng.gen_range(-2.1, 2.1),
        )
    });
    spawn_pop_burst(
        commands,
        target_meshes,
        &material.0,
        pos,
        0.032,
        0.14,
        velocities,
    );
}
