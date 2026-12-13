//! Aggregation helpers for merging per-trial telemetry into candidate stats.

use crate::core::sens_finder::metrics::TrialRecorder;
use crate::core::sens_finder::scoring::{ClickDrillStats, TrackingDrillStats};

pub fn build_click_stats(rec: &TrialRecorder) -> ClickDrillStats {
    let attempts = rec.attempts_done.max(rec.hits);
    let acq_mean = mean(&rec.acq_times);
    let acq_std = std_dev(&rec.acq_times);
    let denom = attempts.max(1) as f32;
    ClickDrillStats {
        attempts,
        hits: rec.hits,
        misses: rec.misses,
        avg_init_move_s: rec.init_move_sum / rec.init_move_count.max(1) as f32,
        avg_acq_time_s: if rec.acq_times.is_empty() { 0.85 } else { acq_mean },
        avg_endpoint_err_deg: rec.endpoint_err_sum / rec.endpoint_err_count.max(1) as f32,
        avg_overshoot_deg: rec.overshoot_sum / denom,
        avg_undershoot_deg: rec.undershoot_sum / denom,
        avg_corrections: rec.corrections_sum / denom,
        avg_excess_corrections: rec.excess_corrections_sum / denom,
        acq_time_std_s: acq_std,
    }
}

pub fn build_tracking_stats(rec: &TrialRecorder) -> TrackingDrillStats {
    let n = rec.track_samples.max(1) as f32;
    let mean_err = rec.err_sum / n;
    let mean_sq = rec.err_sq_sum / n;
    let var = (mean_sq - mean_err * mean_err).max(0.0);
    TrackingDrillStats {
        sample_count: rec.track_samples,
        active_secs: rec.active_elapsed_s,
        on_target_secs: rec.on_target_secs,
        avg_err_deg: mean_err,
        rms_err_deg: mean_sq.sqrt(),
        avg_vel_deg_s: rec.vel_sum / n,
        avg_accel_deg_s2: rec.accel_sum / n,
        avg_directional_lag_deg: rec.lag_sum / n,
        jitter_hz: rec.jitter_reversals as f32 / rec.active_elapsed_s.max(0.5),
        err_std_deg: var.sqrt(),
    }
}

pub fn merge_click_stats(dst: &mut ClickDrillStats, src: &ClickDrillStats) {
    let w1 = dst.attempts as f32;
    let w2 = src.attempts as f32;
    let total = (w1 + w2).max(1.0);
    dst.avg_init_move_s = (dst.avg_init_move_s * w1 + src.avg_init_move_s * w2) / total;
    dst.avg_acq_time_s = (dst.avg_acq_time_s * w1 + src.avg_acq_time_s * w2) / total;
    dst.avg_endpoint_err_deg =
        (dst.avg_endpoint_err_deg * w1 + src.avg_endpoint_err_deg * w2) / total;
    dst.avg_overshoot_deg = (dst.avg_overshoot_deg * w1 + src.avg_overshoot_deg * w2) / total;
    dst.avg_undershoot_deg = (dst.avg_undershoot_deg * w1 + src.avg_undershoot_deg * w2) / total;
    dst.avg_corrections = (dst.avg_corrections * w1 + src.avg_corrections * w2) / total;
    dst.avg_excess_corrections =
        (dst.avg_excess_corrections * w1 + src.avg_excess_corrections * w2) / total;
    dst.acq_time_std_s = (dst.acq_time_std_s * w1 + src.acq_time_std_s * w2) / total;
    dst.attempts += src.attempts;
    dst.hits += src.hits;
    dst.misses += src.misses;
}

pub fn merge_tracking_stats(dst: &mut TrackingDrillStats, src: &TrackingDrillStats) {
    let w1 = dst.sample_count as f32;
    let w2 = src.sample_count as f32;
    let total = (w1 + w2).max(1.0);
    dst.avg_err_deg = (dst.avg_err_deg * w1 + src.avg_err_deg * w2) / total;
    dst.rms_err_deg =
        ((dst.rms_err_deg.powi(2) * w1 + src.rms_err_deg.powi(2) * w2) / total).sqrt();
    dst.avg_vel_deg_s = (dst.avg_vel_deg_s * w1 + src.avg_vel_deg_s * w2) / total;
    dst.avg_accel_deg_s2 = (dst.avg_accel_deg_s2 * w1 + src.avg_accel_deg_s2 * w2) / total;
    dst.avg_directional_lag_deg =
        (dst.avg_directional_lag_deg * w1 + src.avg_directional_lag_deg * w2) / total;
    dst.jitter_hz = (dst.jitter_hz * w1 + src.jitter_hz * w2) / total;
    dst.err_std_deg = (dst.err_std_deg * w1 + src.err_std_deg * w2) / total;
    dst.sample_count += src.sample_count;
    dst.active_secs += src.active_secs;
    dst.on_target_secs += src.on_target_secs;
}

pub fn mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f32>() / values.len() as f32
    }
}

pub fn std_dev(values: &[f32]) -> f32 {
    if values.len() < 2 {
        return 0.0;
    }
    let m = mean(values);
    (values.iter().map(|v| (v - m).powi(2)).sum::<f32>() / values.len() as f32).sqrt()
}
