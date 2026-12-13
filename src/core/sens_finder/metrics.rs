//! Per-frame 3D angular kinematics & behavioral telemetry recorder.
//!
//! Captures overshoot, undershoot, initial movement latency, acquisition time,
//! deliberate vs. excessive corrective sub-movements, tracking RMS error,
//! directional lag, and high-frequency jitter in degrees of angular space.

use bevy::prelude::*;

use crate::core::camera::PlayerCamera;
use crate::core::hit::{AimingAt, Miss, TargetHit};
use crate::core::input::FrameMouseDelta;
use crate::core::sens_finder::drills::SensFinderTarget;
use crate::core::sens_finder::metrics_agg::{
    build_click_stats, build_tracking_stats, merge_click_stats, merge_tracking_stats,
};
use crate::core::sens_finder::optimizer::DrillKind;
use crate::core::sens_finder::scoring::{
    CandidateTelemetry, score_click_drill, score_tracking_drill,
};

const MOVE_THRESHOLD_DEG_S: f32 = 8.0;
const REVERSAL_VEL_DEG_S: f32 = 4.0;

/// Live per-target attempt state for Flicking and Micro-Adjustments.
#[derive(Clone, Debug, Default)]
pub struct ActiveClickAttempt {
    pub active: bool,
    pub elapsed_s: f32,
    pub moved_at_s: Option<f32>,
    pub approach_dir: Vec2,
    pub max_overshoot_deg: f32,
    pub min_undershoot_before_corr: f32,
    pub prev_signed_along: f32,
    pub prev_vel_along: f32,
    pub corrections: u32,
    pub reached_near_stop: bool,
}

/// Accumulates telemetry for a single active trial (one candidate × one drill).
#[derive(Resource, Clone, Debug, Default)]
pub struct TrialRecorder {
    pub active_drill: Option<DrillKind>,
    pub measuring: bool,
    pub invalidated: bool,
    pub total_input_counts: f32,
    pub active_elapsed_s: f32,

    // Click drill accumulators
    pub attempt: ActiveClickAttempt,
    pub hits: u32,
    pub misses: u32,
    pub attempts_done: u32,
    pub init_move_sum: f32,
    pub init_move_count: u32,
    pub acq_times: Vec<f32>,
    pub endpoint_err_sum: f32,
    pub endpoint_err_count: u32,
    pub overshoot_sum: f32,
    pub undershoot_sum: f32,
    pub corrections_sum: f32,
    pub excess_corrections_sum: f32,

    // Tracking drill accumulators
    pub track_samples: u32,
    pub on_target_secs: f32,
    pub err_sum: f32,
    pub err_sq_sum: f32,
    pub vel_sum: f32,
    pub accel_sum: f32,
    pub lag_sum: f32,
    pub jitter_reversals: u32,
    pub prev_cam_vel: Vec2,
    pub prev_target_pos: Option<Vec3>,
    pub prev_err_sign_x: f32,
}

impl TrialRecorder {
    pub fn reset_for_trial(&mut self, drill: DrillKind) {
        *self = Self::default();
        self.active_drill = Some(drill);
    }

    pub fn begin_click_attempt(&mut self, err_vec: Vec2) {
        let dist = err_vec.length();
        let dir = if dist > 0.01 { err_vec / dist } else { Vec2::X };
        self.attempt = ActiveClickAttempt {
            active: true,
            elapsed_s: 0.0,
            moved_at_s: None,
            approach_dir: dir,
            max_overshoot_deg: 0.0,
            min_undershoot_before_corr: dist,
            prev_signed_along: dist,
            prev_vel_along: 0.0,
            corrections: 0,
            reached_near_stop: false,
        };
    }

    pub fn is_valid(&self) -> bool {
        if self.invalidated || self.total_input_counts < 15.0 {
            return false;
        }
        match self.active_drill {
            Some(DrillKind::Tracking) => self.track_samples >= 20 && self.active_elapsed_s >= 2.0,
            Some(DrillKind::Flick | DrillKind::MicroAdjust) => {
                (self.hits + self.misses) >= 2 || self.attempts_done >= 2
            }
            None => false,
        }
    }

    /// Merges this trial's validated measurements into the candidate's aggregate telemetry.
    pub fn flush_into(&self, candidate: &mut CandidateTelemetry) {
        if !self.is_valid() {
            return;
        }
        candidate.valid_trials += 1;

        match self.active_drill {
            Some(DrillKind::Flick) => {
                let stats = build_click_stats(self);
                candidate.trial_scores.push(score_click_drill(&stats, false));
                merge_click_stats(&mut candidate.flick, &stats);
            }
            Some(DrillKind::MicroAdjust) => {
                let stats = build_click_stats(self);
                candidate.trial_scores.push(score_click_drill(&stats, true));
                merge_click_stats(&mut candidate.micro, &stats);
            }
            Some(DrillKind::Tracking) => {
                let stats = build_tracking_stats(self);
                candidate.trial_scores.push(score_tracking_drill(&stats));
                merge_tracking_stats(&mut candidate.tracking, &stats);
            }
            None => {}
        }
    }
}

/// Computes local angular error `(yaw_err_deg, pitch_err_deg)` from camera forward to `target_pos`.
pub fn angular_error_deg(cam: &Transform, target_pos: Vec3) -> Vec2 {
    let to_target = (target_pos - cam.translation).normalize_or_zero();
    if to_target == Vec3::ZERO {
        return Vec2::ZERO;
    }
    let local = cam.rotation.inverse() * to_target;
    let forward = (-local.z).max(0.001);
    let yaw_err = local.x.atan2(forward).to_degrees();
    let pitch_err = local.y.atan2(forward).to_degrees();
    Vec2::new(yaw_err, pitch_err)
}

/// Per-frame behavioral sampler running during `AppState::SensFinderPlaying`.
#[allow(clippy::too_many_arguments)]
pub fn sample_trial_metrics(
    time: Res<Time>,
    frame_delta: Res<FrameMouseDelta>,
    aiming: Res<AimingAt>,
    cameras: Query<&Transform, With<PlayerCamera>>,
    targets: Query<(Entity, &Transform), With<SensFinderTarget>>,
    mut hits: MessageReader<TargetHit>,
    mut misses: MessageReader<Miss>,
    mut rec: ResMut<TrialRecorder>,
) {
    if !rec.measuring || rec.invalidated {
        hits.clear();
        misses.clear();
        return;
    }
    let dt = time.delta_secs().clamp(0.0005, 0.1);
    let Ok(cam) = cameras.single() else {
        return;
    };

    rec.active_elapsed_s += dt;
    rec.total_input_counts += frame_delta.0.length();

    // Find nearest active diagnostic target.
    let target_info = targets
        .iter()
        .map(|(e, t)| (e, t.translation, angular_error_deg(cam, t.translation)))
        .min_by(|a, b| a.2.length().total_cmp(&b.2.length()));

    match rec.active_drill {
        Some(DrillKind::Tracking) => {
            if let Some((entity, pos, err_vec)) = target_info {
                let err_mag = err_vec.length();
                rec.track_samples += 1;
                rec.err_sum += err_mag;
                rec.err_sq_sum += err_mag * err_mag;
                if aiming.0 == Some(entity) {
                    rec.on_target_secs += dt;
                }
                let cam_vel = frame_delta.0 / dt;
                let accel = (cam_vel - rec.prev_cam_vel).length() / dt;
                rec.vel_sum += cam_vel.length();
                rec.accel_sum += accel;
                rec.prev_cam_vel = cam_vel;

                // Directional lag: project angular error onto target's angular motion direction.
                if let Some(prev_pos) = rec.prev_target_pos {
                    let prev_err = angular_error_deg(cam, prev_pos);
                    let target_step = err_vec - prev_err;
                    if target_step.length() > 0.01 {
                        let lag = err_vec.dot(target_step.normalize());
                        rec.lag_sum += lag;
                    }
                }
                rec.prev_target_pos = Some(pos);

                // High-frequency jitter: sign reversals in horizontal error near target.
                if err_vec.x.abs() > 0.15 && err_mag < 6.0 {
                    let sign = err_vec.x.signum();
                    if rec.prev_err_sign_x != 0.0 && sign != rec.prev_err_sign_x {
                        rec.jitter_reversals += 1;
                    }
                    rec.prev_err_sign_x = sign;
                }
            }
            hits.clear();
            misses.clear();
        }
        Some(DrillKind::Flick | DrillKind::MicroAdjust) => {
            if let Some((_, _, err_vec)) = target_info {
                if !rec.attempt.active {
                    rec.begin_click_attempt(err_vec);
                }
                rec.attempt.elapsed_s += dt;
                let signed_along = err_vec.dot(rec.attempt.approach_dir);
                let vel_along = (rec.attempt.prev_signed_along - signed_along) / dt;

                if rec.attempt.moved_at_s.is_none() && vel_along.abs() > MOVE_THRESHOLD_DEG_S {
                    rec.attempt.moved_at_s = Some(rec.attempt.elapsed_s);
                }
                if signed_along < 0.0 {
                    rec.attempt.max_overshoot_deg =
                        rec.attempt.max_overshoot_deg.max(-signed_along);
                } else if rec.attempt.moved_at_s.is_some()
                    && !rec.attempt.reached_near_stop
                    && vel_along < REVERSAL_VEL_DEG_S
                {
                    rec.attempt.reached_near_stop = true;
                    rec.attempt.min_undershoot_before_corr = signed_along;
                }
                if rec.attempt.prev_vel_along.abs() > REVERSAL_VEL_DEG_S
                    && vel_along.abs() > REVERSAL_VEL_DEG_S
                    && rec.attempt.prev_vel_along.signum() != vel_along.signum()
                {
                    rec.attempt.corrections += 1;
                }
                rec.attempt.prev_signed_along = signed_along;
                rec.attempt.prev_vel_along = vel_along;

                let current_err = err_vec.length();
                for _ in hits.read() {
                    rec.hits += 1;
                    rec.attempts_done += 1;
                    if let Some(t0) = rec.attempt.moved_at_s {
                        rec.init_move_sum += t0;
                        rec.init_move_count += 1;
                    }
                    let acq = rec.attempt.elapsed_s;
                    rec.acq_times.push(acq);
                    rec.endpoint_err_sum += current_err;
                    rec.endpoint_err_count += 1;
                    rec.overshoot_sum += rec.attempt.max_overshoot_deg;
                    if rec.attempt.max_overshoot_deg < 0.3 && rec.attempt.reached_near_stop {
                        rec.undershoot_sum += rec.attempt.min_undershoot_before_corr;
                    }
                    rec.corrections_sum += rec.attempt.corrections as f32;
                    rec.excess_corrections_sum += rec.attempt.corrections.saturating_sub(1) as f32;
                    rec.attempt.active = false;
                }
                for _ in misses.read() {
                    rec.misses += 1;
                    rec.endpoint_err_sum += current_err;
                    rec.endpoint_err_count += 1;
                }
            }
        }
        None => {
            hits.clear();
            misses.clear();
        }
    }
}
