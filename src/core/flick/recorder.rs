//! Centralized gameplay telemetry recorder for Click-mode tasks (`GameplaySet::Feedback`).

use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::config::Settings;
use crate::core::hit::{AimingAt, Expired, Miss, Target, TargetExpired, TargetHit};
use crate::core::raycast::live_world_translation;
use crate::core::round::RoundTimer;
use crate::core::score::scoring_mode;
use crate::core::task_api::{ScoringMode, SelectedTask, TaskRegistry};

use super::math::{
    angular_error_deg, classify_and_summarize, downsample_samples, project_error,
    target_angular_radius_deg,
};
use super::targeting::{TargetCandidate, recent_aim_motion_deg, select_active_target};
use super::types::{
    ActiveFlick, CompletedFlick, FlickPhase, FlickSample, FlickSessionData, LiveFlickState,
    TrailPoint, TransientCue,
};

const TRAIL_LIFETIME_S: f32 = 0.35;
const CUE_LIFETIME_S: f32 = 0.48;
const MAX_STORED_SAMPLES: usize = 48;
const MOVE_START_DEG_S: f32 = 12.0;

/// Clears live and session flick telemetry at the start of every new round.
pub fn reset_flick_state(
    mut live: ResMut<LiveFlickState>,
    mut session: ResMut<FlickSessionData>,
) {
    live.reset();
    session.reset();
}

/// Records real-time flick kinematics and finalizes per-shot `CompletedFlick` records.
#[allow(clippy::too_many_arguments)]
pub fn record_flick_telemetry(
    time: Res<Time>,
    settings: Res<Settings>,
    registry: Res<TaskRegistry>,
    selected: Res<SelectedTask>,
    timer: Res<RoundTimer>,
    aiming: Res<AimingAt>,
    cameras: Query<&Transform, With<PlayerCamera>>,
    targets: Query<(Entity, &Target, &Transform), Without<Expired>>,
    parents: Query<&ChildOf>,
    all_transforms: Query<&Transform>,
    mut hits: MessageReader<TargetHit>,
    mut misses: MessageReader<Miss>,
    mut expired: MessageReader<TargetExpired>,
    mut live: ResMut<LiveFlickState>,
    mut session: ResMut<FlickSessionData>,
) {
    if scoring_mode(&registry, &selected) != ScoringMode::Click {
        live.active = None;
        live.next_target = None;
        return;
    }

    let Ok(cam) = cameras.single() else {
        return;
    };
    let dt = time.delta_secs().clamp(0.0001, 0.1);
    let cam_fwd = *cam.forward();

    // 1. Age and prune rolling trail and transient feedback cues
    for pt in &mut live.trail {
        pt.age_s += dt;
    }
    live.trail.retain(|pt| pt.age_s <= TRAIL_LIFETIME_S);

    for cue in &mut live.cues {
        cue.age_s += dt;
    }
    live.cues.retain(|cue| cue.age_s <= cue.lifetime_s);

    // 2. Gather live candidate targets with world positions & angular errors
    let mut candidates: Vec<TargetCandidate> = Vec::new();
    for (entity, target, local_tf) in &targets {
        let pos = live_world_translation(entity, local_tf, &parents, &all_transforms);
        let err = angular_error_deg(cam, pos);
        let dist_deg = err.length();
        let rad_deg = target_angular_radius_deg(cam, pos, &target.shape);
        candidates.push((entity, pos, dist_deg, err, rad_deg));
    }

    // 3. Handle expired active target
    for ev in expired.read() {
        if live.active.as_ref().is_some_and(|a| a.target == ev.entity) {
            live.active = None;
        }
    }

    // 4. Process shots (TargetHit / Miss) before choosing next active target
    let round_time_s = (timer.duration - timer.remaining).max(0.0);
    let mut shot_resolved = false;

    for hit in hits.read() {
        shot_resolved = true;
        if let Some(active) = live.active.take() {
            finalize_flick(&active, true, round_time_s, &mut live, &mut session);
        } else if let Some((_, pos, _, err, rad)) = candidates.iter().find(|c| c.0 == hit.entity) {
            let synthetic = start_active_flick(hit.entity, *pos, *err, *rad, cam_fwd, live.last_anchor_dir);
            finalize_flick(&synthetic, true, round_time_s, &mut live, &mut session);
        }
        live.last_anchor_dir = Some(cam_fwd);
    }

    for _ in misses.read() {
        shot_resolved = true;
        if let Some(active) = live.active.take()
            && !active.samples.is_empty()
        {
            finalize_flick(&active, false, round_time_s, &mut live, &mut session);
        }
        live.last_anchor_dir = Some(cam_fwd);
    }

    // 5. Select or maintain active target (motion-aware) & secondary chain target
    let move_vec = recent_aim_motion_deg(cam, &live.trail);
    let chosen = select_active_target(
        aiming.0,
        live.active.as_ref().map(|a| a.target),
        move_vec,
        &candidates,
    );
    if let Some((entity, pos, _, err, rad)) = chosen {
        let needs_new = live.active.as_ref().is_none_or(|a| a.target != entity || shot_resolved);
        if needs_new {
            let anchor = live.active.as_ref().map(|a| a.origin_dir).or(live.last_anchor_dir);
            live.active = Some(start_active_flick(entity, pos, err, rad, cam_fwd, anchor));
        }
    } else {
        live.active = None;
    }

    let active_ref = live.active.as_ref().map(|a| (a.target, a.target_pos));
    live.next_target = active_ref.and_then(|(active_e, active_pos)| {
        candidates
            .iter()
            .filter(|c| c.0 != active_e)
            .min_by(|a, b| a.1.distance_squared(active_pos).total_cmp(&b.1.distance_squared(active_pos)))
            .map(|c| (c.0, c.1))
    });

    // 6. Sample active flick kinematics
    let mut trail_perp = 0.0f32;

    if let Some(active) = live.active.as_mut()
        && let Some(&(_, pos, _, err, rad)) = candidates.iter().find(|c| c.0 == active.target)
    {
        active.target_pos = pos;
        active.target_radius_deg = rad;
        active.elapsed_s += dt;

        let speed = (err - active.prev_err_deg).length() / dt;
        active.prev_err_deg = err;
        active.current_speed_deg_s = speed;
        active.peak_speed_deg_s = active.peak_speed_deg_s.max(speed);
        if active.moved_at_s.is_none() && speed >= MOVE_START_DEG_S {
            active.moved_at_s = Some(active.elapsed_s);
        }

        let (along_deg, along_norm, perp_deg) =
            project_error(err, active.approach_dir, active.start_dist_deg);
        active.current_along_deg = along_deg;
        active.current_perp_deg = perp_deg;

        let on_target = aiming.0 == Some(active.target);
        if on_target {
            active.on_target_dwell_s += dt;
            active.max_dwell_s = active.max_dwell_s.max(active.on_target_dwell_s);
        } else {
            active.on_target_dwell_s = 0.0;
        }

        let hes_s = settings.flick_assist.hesitation_threshold_ms * 0.001;
        let lz_deg = active.target_radius_deg * settings.flick_assist.landing_zone_scale;
        active.phase = if on_target && active.on_target_dwell_s >= hes_s {
            FlickPhase::OnTargetHesitating
        } else if on_target || err.length() <= lz_deg {
            FlickPhase::MicroCorrecting
        } else if active.moved_at_s.is_some() {
            FlickPhase::InitialFlick
        } else {
            FlickPhase::Idle
        };

        if active.samples.len() < 480 {
            active.samples.push(FlickSample {
                t_ms: active.elapsed_s * 1000.0,
                err_deg: err,
                along_norm,
                perp_deg,
                speed_deg_s: speed,
                on_target,
            });
        }
        trail_perp = perp_deg;
    }

    live.trail.push(TrailPoint { world_dir: cam_fwd, age_s: 0.0, perp_deg: trail_perp });
}

fn start_active_flick(
    entity: Entity,
    pos: Vec3,
    err: Vec2,
    radius_deg: f32,
    cam_fwd: Vec3,
    last_anchor: Option<Vec3>,
) -> ActiveFlick {
    let dist = err.length().max(0.1);
    let approach_dir = if dist > 0.05 { err / dist } else { Vec2::X };
    ActiveFlick {
        target: entity,
        target_pos: pos,
        target_radius_deg: radius_deg,
        origin_dir: last_anchor.unwrap_or(cam_fwd),
        approach_dir,
        start_dist_deg: dist,
        elapsed_s: 0.0,
        moved_at_s: None,
        on_target_dwell_s: 0.0,
        max_dwell_s: 0.0,
        peak_speed_deg_s: 0.0,
        current_speed_deg_s: 0.0,
        current_perp_deg: 0.0,
        current_along_deg: dist,
        prev_err_deg: err,
        phase: FlickPhase::Idle,
        samples: vec![FlickSample {
            t_ms: 0.0,
            err_deg: err,
            along_norm: 1.0,
            perp_deg: 0.0,
            speed_deg_s: 0.0,
            on_target: false,
        }],
    }
}

fn finalize_flick(
    active: &ActiveFlick,
    hit: bool,
    round_time_s: f32,
    live: &mut LiveFlickState,
    session: &mut FlickSessionData,
) {
    let metrics = classify_and_summarize(
        &active.samples,
        active.start_dist_deg,
        active.target_radius_deg,
    );
    let hesitation_ms = (active.max_dwell_s * 1000.0).max(0.0);
    let index = (session.flicks.len() as u32) + 1;

    session.push(CompletedFlick {
        index,
        round_time_s,
        hit,
        outcome: metrics.outcome,
        start_dist_deg: active.start_dist_deg,
        flick_duration_ms: metrics.flick_duration_ms,
        peak_speed_deg_s: metrics.peak_speed_deg_s,
        max_deviation_deg: metrics.max_deviation_deg,
        overshoot_deg: metrics.overshoot_deg,
        undershoot_deg: metrics.undershoot_deg,
        correction_count: metrics.correction_count,
        hesitation_ms,
        target_radius_deg: active.target_radius_deg,
        samples: downsample_samples(&active.samples, MAX_STORED_SAMPLES),
    });

    live.cues.push(TransientCue {
        world_pos: active.target_pos,
        age_s: 0.0,
        lifetime_s: CUE_LIFETIME_S,
        outcome: metrics.outcome,
        approach_dir_deg: active.approach_dir,
        hit,
    });
}
