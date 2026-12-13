//! Confidence estimation and data-driven behavioral insight generation
//! for the Adaptive Sensitivity Finder.

use crate::core::sens_finder::scoring::{CandidateScore, ConfidenceLevel};

pub fn estimate_confidence(
    candidates: &[CandidateScore],
    best_idx: usize,
    margin: f32,
) -> (ConfidenceLevel, f32) {
    let best = &candidates[best_idx];
    let total_trials: u32 = candidates.iter().map(|c| c.valid_trials).sum();

    let sample_factor = (total_trials as f32 / 24.0).clamp(0.2, 1.0);
    let margin_factor = (margin / 7.0).clamp(0.0, 1.0);
    let variance_factor = (1.0 - best.trial_std / 14.0).clamp(0.25, 1.0);

    let mut top_drills = 0u32;
    let best_f = candidates.iter().map(|c| c.flick_score).fold(0.0f32, f32::max);
    let best_t = candidates.iter().map(|c| c.tracking_score).fold(0.0f32, f32::max);
    let best_m = candidates.iter().map(|c| c.micro_score).fold(0.0f32, f32::max);
    if best.flick_score >= best_f - 4.0 {
        top_drills += 1;
    }
    if best.tracking_score >= best_t - 4.0 {
        top_drills += 1;
    }
    if best.micro_score >= best_m - 4.0 {
        top_drills += 1;
    }
    let agreement_factor = match top_drills {
        3 => 1.0,
        2 => 0.78,
        1 => 0.52,
        _ => 0.35,
    };

    let pct = (sample_factor * 0.25
        + margin_factor * 0.35
        + variance_factor * 0.20
        + agreement_factor * 0.20)
        * 100.0;

    let level = if candidates.len() < 2 || margin < 1.6 {
        ConfidenceLevel::Inconclusive
    } else if pct >= 74.0 && margin >= 3.5 {
        ConfidenceLevel::High
    } else if pct >= 52.0 {
        ConfidenceLevel::Medium
    } else {
        ConfidenceLevel::Low
    };
    (level, pct.clamp(5.0, 98.0))
}

pub fn generate_insights(
    candidates: &[CandidateScore],
    best_idx: usize,
    baseline_idx: usize,
    margin: f32,
) -> Vec<String> {
    let mut out = Vec::new();
    let best = &candidates[best_idx];
    let base = &candidates[baseline_idx];

    if margin < 1.6 && candidates.len() > 1 {
        out.push(
            "Top sensitivity candidates scored within 1.6 points — treat this range as similarly suitable."
                .into(),
        );
    } else if (best.cm_per_360 - base.cm_per_360).abs() > 1.5 {
        let dir = if best.cm_per_360 > base.cm_per_360 {
            "slower (higher cm/360°)"
        } else {
            "faster (lower cm/360°)"
        };
        let delta = best.total_score - base.total_score;
        out.push(format!(
            "A {dir} sensitivity improved your composite score by {delta:+.1} pts over baseline."
        ));
    } else {
        out.push(
            "Your current baseline sensitivity is already closely aligned with your best measured range."
                .into(),
        );
    }

    let faster: Vec<&CandidateScore> = candidates
        .iter()
        .filter(|c| c.cm_per_360 < best.cm_per_360 - 2.0)
        .collect();
    if !faster.is_empty() {
        let avg_fast_over: f32 = faster
            .iter()
            .map(|c| c.telemetry.flick.avg_overshoot_deg)
            .sum::<f32>()
            / faster.len() as f32;
        if avg_fast_over > best.telemetry.flick.avg_overshoot_deg + 0.45 {
            out.push(format!(
                "Faster sensitivities increased flick overshoot ({avg_fast_over:.1}° vs {:.1}° at recommended).",
                best.telemetry.flick.avg_overshoot_deg
            ));
        }
    }

    let slower: Vec<&CandidateScore> = candidates
        .iter()
        .filter(|c| c.cm_per_360 > best.cm_per_360 + 2.0)
        .collect();
    if !slower.is_empty() {
        let avg_slow_under: f32 = slower
            .iter()
            .map(|c| c.telemetry.flick.avg_undershoot_deg)
            .sum::<f32>()
            / slower.len() as f32;
        if avg_slow_under > best.telemetry.flick.avg_undershoot_deg + 0.45 {
            out.push(format!(
                "Slower sensitivities increased flick undershoot ({avg_slow_under:.1}° vs {:.1}° at recommended).",
                best.telemetry.flick.avg_undershoot_deg
            ));
        }
    }

    if best.telemetry.tracking.sample_count > 10 {
        out.push(format!(
            "Tracking held {:.0}% time-on-target with {:.2}° RMS angular error at {:.1} cm/360°.",
            best.telemetry.tracking.on_target_ratio() * 100.0,
            best.telemetry.tracking.rms_err_deg,
            best.cm_per_360
        ));
    }

    if best.telemetry.micro.hits + best.telemetry.micro.misses > 0 {
        out.push(format!(
            "Micro-adjustments reached {:.0}% accuracy with {:.1} avg corrections per target.",
            best.telemetry.micro.accuracy() * 100.0,
            best.telemetry.micro.avg_corrections
        ));
    }

    out
}

#[cfg(test)]
mod tests {
    use crate::core::sens_finder::game_profiles::GameId;
    use crate::core::sens_finder::history::TestDurationMode;
    use crate::core::sens_finder::scoring::{
        CandidateTelemetry, ClickDrillStats, ConfidenceLevel, ScoreWeights, TrackingDrillStats,
        build_report,
    };

    fn sample_telemetry(cm: f32, acc: f32, err: f32, overshoot: f32) -> CandidateTelemetry {
        let hits = (acc * 20.0).round() as u32;
        let misses = 20u32.saturating_sub(hits);
        CandidateTelemetry {
            cm_per_360: cm,
            is_baseline: (cm - 40.0).abs() < 0.1,
            valid_trials: 6,
            flick: ClickDrillStats {
                attempts: 20,
                hits,
                misses,
                avg_init_move_s: 0.18,
                avg_acq_time_s: 0.48,
                avg_endpoint_err_deg: err,
                avg_overshoot_deg: overshoot,
                avg_undershoot_deg: 0.6,
                avg_corrections: 1.2,
                avg_excess_corrections: 0.2,
                acq_time_std_s: 0.08,
            },
            tracking: TrackingDrillStats {
                sample_count: 400,
                active_secs: 10.0,
                on_target_secs: acc * 8.0,
                avg_err_deg: err,
                rms_err_deg: err * 1.2,
                avg_vel_deg_s: 25.0,
                avg_accel_deg_s2: 40.0,
                avg_directional_lag_deg: 0.8,
                jitter_hz: 2.5,
                err_std_deg: 0.9,
            },
            micro: ClickDrillStats {
                attempts: 20,
                hits,
                misses,
                avg_init_move_s: 0.16,
                avg_acq_time_s: 0.40,
                avg_endpoint_err_deg: err * 0.6,
                avg_overshoot_deg: overshoot * 0.5,
                avg_undershoot_deg: 0.4,
                avg_corrections: 1.1,
                avg_excess_corrections: 0.1,
                acq_time_std_s: 0.06,
            },
            trial_scores: vec![75.0, 77.0, 76.0],
        }
    }

    #[test]
    fn selects_clear_winner_with_high_confidence() {
        let list = vec![
            sample_telemetry(28.0, 0.65, 3.2, 2.8),
            sample_telemetry(35.0, 0.90, 1.0, 0.5),
            sample_telemetry(40.0, 0.78, 1.8, 0.7),
            sample_telemetry(48.0, 0.70, 2.4, 0.4),
        ];
        let report = build_report(
            GameId::Valorant,
            800.0,
            TestDurationMode::Extended5Min,
            40.0,
            &list,
            ScoreWeights::default(),
        );
        assert!(!report.insufficient_data);
        assert!((report.recommended_cm360 - 35.0).abs() < 0.01);
        assert!(matches!(
            report.confidence,
            ConfidenceLevel::High | ConfidenceLevel::Medium
        ));
        assert!(!report.insights.is_empty());
    }

    #[test]
    fn detects_near_tie_as_inconclusive() {
        let list = vec![
            sample_telemetry(36.0, 0.84, 1.3, 0.6),
            sample_telemetry(40.0, 0.84, 1.3, 0.6),
        ];
        let report = build_report(
            GameId::Cs2,
            800.0,
            TestDurationMode::Quick3Min,
            40.0,
            &list,
            ScoreWeights::default(),
        );
        assert_eq!(report.confidence, ConfidenceLevel::Inconclusive);
    }
}
