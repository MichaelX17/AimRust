//! Pure kinematic math, angular projection, and flick outcome classification.

use bevy::prelude::*;

use crate::core::hit::TargetShape;

use super::types::{FlickDiagnosis, FlickOutcome, FlickSample};

const STOP_SPEED_DEG_S: f32 = 18.0;
const FAST_FLICK_SPEED_DEG_S: f32 = 45.0;
const REVERSAL_DELTA_DEG: f32 = 0.12;
const OUTCOME_MARGIN_RATIO: f32 = 0.35;

/// Summary metrics derived from a completed flick's sample sequence.
#[derive(Clone, Copy, Debug, Default)]
pub struct FlickMetrics {
    pub outcome: FlickOutcome,
    pub flick_duration_ms: f32,
    pub peak_speed_deg_s: f32,
    pub max_deviation_deg: f32,
    pub overshoot_deg: f32,
    pub undershoot_deg: f32,
    pub correction_count: u32,
}

/// Local angular error `(yaw_deg, pitch_deg)` from camera forward to `target_pos`.
pub fn angular_error_deg(cam: &Transform, target_pos: Vec3) -> Vec2 {
    let to_target = (target_pos - cam.translation).normalize_or_zero();
    if !to_target.is_finite() || to_target == Vec3::ZERO {
        return Vec2::ZERO;
    }
    let local = cam.rotation.inverse() * to_target;
    let forward = (-local.z).max(0.001);
    let yaw = local.x.atan2(forward).to_degrees();
    let pitch = local.y.atan2(forward).to_degrees();
    if yaw.is_finite() && pitch.is_finite() {
        Vec2::new(yaw, pitch)
    } else {
        Vec2::ZERO
    }
}

/// Approximate angular radius (degrees) subtended by a target from `cam`.
pub fn target_angular_radius_deg(
    cam: &Transform,
    target_pos: Vec3,
    shape: &TargetShape,
) -> f32 {
    let dist = cam.translation.distance(target_pos).max(0.25);
    let world_radius = match *shape {
        TargetShape::Sphere { radius } => radius.max(0.02),
        TargetShape::Box { half_extents } => {
            half_extents.x.max(half_extents.y).max(0.02)
        }
    };
    (world_radius / dist).atan().to_degrees().clamp(0.25, 25.0)
}

/// Projects `err_deg` onto `approach_dir` (unit vector from start toward target).
/// Returns `(signed_along_deg, along_norm, signed_perp_deg)`:
/// - `signed_along_deg > 0`: still short of target
/// - `signed_along_deg < 0`: overshot past target
pub fn project_error(err_deg: Vec2, approach_dir: Vec2, start_dist_deg: f32) -> (f32, f32, f32) {
    let dir = if approach_dir.length_squared() > 1e-6 {
        approach_dir.normalize()
    } else {
        Vec2::X
    };
    let signed_along = err_deg.dot(dir);
    let denom = start_dist_deg.max(0.25);
    let along_norm = signed_along / denom;
    let signed_perp = dir.perp_dot(err_deg);
    (signed_along, along_norm, signed_perp)
}

/// Classifies a completed flick and computes its aggregate kinematic metrics.
pub fn classify_and_summarize(
    samples: &[FlickSample],
    start_dist_deg: f32,
    target_radius_deg: f32,
) -> FlickMetrics {
    if samples.is_empty() {
        return FlickMetrics::default();
    }

    let tol_deg = (target_radius_deg * OUTCOME_MARGIN_RATIO).max(0.22);
    let denom = start_dist_deg.max(0.25);

    let mut peak_speed = 0.0f32;
    let mut max_dev = 0.0f32;
    let mut max_overshoot = 0.0f32;
    let mut saw_fast_phase = false;
    let mut first_stop_short_deg = 0.0f32;
    let mut reached_stop = false;
    let mut corrections = 0u32;

    let mut prev_along = samples[0].along_norm * denom;
    let mut prev_delta_sign = 0.0f32;
    let mut peak_idx = 0usize;

    for (i, s) in samples.iter().enumerate() {
        if s.speed_deg_s > peak_speed {
            peak_speed = s.speed_deg_s;
            peak_idx = i;
        }
        if s.speed_deg_s >= FAST_FLICK_SPEED_DEG_S {
            saw_fast_phase = true;
        }
        max_dev = max_dev.max(s.perp_deg.abs());

        let along_deg = s.along_norm * denom;
        if along_deg < 0.0 {
            max_overshoot = max_overshoot.max(-along_deg);
        }

        // Detect end of initial fast flick (short-stop check)
        if saw_fast_phase && !reached_stop && i > peak_idx && s.speed_deg_s <= STOP_SPEED_DEG_S {
            reached_stop = true;
            if along_deg > tol_deg {
                first_stop_short_deg = along_deg;
            }
        }

        // Count reversals after the peak-velocity phase
        if i > peak_idx {
            let delta = along_deg - prev_along;
            if delta.abs() >= REVERSAL_DELTA_DEG {
                let sign = delta.signum();
                if prev_delta_sign != 0.0 && sign != prev_delta_sign {
                    corrections += 1;
                }
                prev_delta_sign = sign;
            }
        }
        prev_along = along_deg;
    }

    // If the player never crossed target and ended short on a miss, record undershoot.
    let final_along = samples.last().map_or(0.0, |s| s.along_norm * denom);
    let undershoot_deg = if first_stop_short_deg > 0.0 {
        first_stop_short_deg
    } else if final_along > tol_deg {
        final_along
    } else {
        0.0
    };

    let outcome = if max_overshoot > tol_deg {
        FlickOutcome::Overshoot
    } else if undershoot_deg > tol_deg {
        FlickOutcome::Undershoot
    } else {
        FlickOutcome::Perfect
    };

    let first_t = samples.first().map_or(0.0, |s| s.t_ms);
    let last_t = samples.last().map_or(0.0, |s| s.t_ms);

    FlickMetrics {
        outcome,
        flick_duration_ms: (last_t - first_t).max(0.0),
        peak_speed_deg_s: peak_speed,
        max_deviation_deg: max_dev,
        overshoot_deg: max_overshoot,
        undershoot_deg,
        correction_count: corrections,
    }
}

/// Downsamples a sample trace to at most `max_points`, preserving endpoints.
pub fn downsample_samples(samples: &[FlickSample], max_points: usize) -> Vec<FlickSample> {
    if samples.len() <= max_points || max_points < 2 {
        return samples.to_vec();
    }
    let mut out = Vec::with_capacity(max_points);
    let last_idx = samples.len() - 1;
    let step = last_idx as f32 / (max_points - 1) as f32;
    for i in 0..max_points {
        let idx = ((i as f32 * step).round() as usize).min(last_idx);
        out.push(samples[idx]);
    }
    out
}

/// Produces a concise session-level coaching diagnosis from aggregate flick stats.
pub fn diagnose_session(
    count: usize,
    overshoot_rate: f32,
    undershoot_rate: f32,
    avg_deviation_deg: f32,
    avg_hesitation_ms: f32,
    avg_peak_speed_deg_s: f32,
) -> FlickDiagnosis {
    if count < 3 {
        return FlickDiagnosis::InsufficientData;
    }
    if overshoot_rate >= 0.35 && overshoot_rate >= undershoot_rate {
        FlickDiagnosis::Overshooting
    } else if undershoot_rate >= 0.35 {
        FlickDiagnosis::Undershooting
    } else if avg_hesitation_ms >= 135.0 {
        FlickDiagnosis::HighHesitation
    } else if avg_deviation_deg >= 1.6 {
        FlickDiagnosis::CurvedPaths
    } else if avg_peak_speed_deg_s < 55.0 {
        FlickDiagnosis::SlowFlicks
    } else {
        FlickDiagnosis::Balanced
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sample(t_ms: f32, along_norm: f32, perp_deg: f32, speed: f32, on_target: bool) -> FlickSample {
        FlickSample {
            t_ms,
            err_deg: Vec2::new(along_norm * 10.0, perp_deg),
            along_norm,
            perp_deg,
            speed_deg_s: speed,
            on_target,
        }
    }

    #[test]
    fn classifies_straight_perfect_flick() {
        let samples = vec![
            make_sample(0.0, 1.0, 0.0, 20.0, false),
            make_sample(60.0, 0.55, 0.12, 120.0, false),
            make_sample(120.0, 0.12, 0.08, 70.0, false),
            make_sample(165.0, 0.02, 0.04, 14.0, true),
        ];
        let m = classify_and_summarize(&samples, 10.0, 1.2);
        assert_eq!(m.outcome, FlickOutcome::Perfect);
        assert!((m.flick_duration_ms - 165.0).abs() < 1e-3);
        assert!(m.max_deviation_deg < 0.2);
    }

    #[test]
    fn classifies_overshoot_with_correction() {
        let samples = vec![
            make_sample(0.0, 1.0, 0.0, 30.0, false),
            make_sample(70.0, 0.2, 0.3, 180.0, false),
            make_sample(110.0, -0.22, 0.4, 90.0, false), // 2.2 deg past target
            make_sample(170.0, -0.05, 0.1, 35.0, false),
            make_sample(210.0, 0.01, 0.0, 10.0, true),
        ];
        let m = classify_and_summarize(&samples, 10.0, 1.0);
        assert_eq!(m.outcome, FlickOutcome::Overshoot);
        assert!(m.overshoot_deg >= 2.0);
        assert!(m.correction_count >= 1);
    }

    #[test]
    fn classifies_undershoot_short_stop() {
        let samples = vec![
            make_sample(0.0, 1.0, 0.0, 20.0, false),
            make_sample(60.0, 0.5, 0.1, 130.0, false),
            make_sample(120.0, 0.25, 0.15, 12.0, false), // stopped 2.5 deg short
            make_sample(190.0, 0.03, 0.05, 35.0, true),
        ];
        let m = classify_and_summarize(&samples, 10.0, 1.0);
        assert_eq!(m.outcome, FlickOutcome::Undershoot);
        assert!(m.undershoot_deg >= 2.4);
    }

    #[test]
    fn tracks_curved_path_deviation_and_downsampling() {
        let mut samples = Vec::new();
        for i in 0..80 {
            let t = i as f32 * 3.0;
            let frac = i as f32 / 79.0;
            let perp = (frac * std::f32::consts::PI).sin() * 2.8;
            samples.push(make_sample(t, 1.0 - frac, perp, 80.0, frac > 0.95));
        }
        let m = classify_and_summarize(&samples, 10.0, 1.0);
        assert!(m.max_deviation_deg > 2.7);
        let ds = downsample_samples(&samples, 48);
        assert_eq!(ds.len(), 48);
        assert!((ds[0].t_ms - samples[0].t_ms).abs() < 1e-4);
        assert!((ds[47].t_ms - samples[79].t_ms).abs() < 1e-4);
    }
}
