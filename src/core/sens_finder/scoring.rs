//! Normalized multi-drill performance scoring, confidence estimation, and
//! data-driven behavioral insight generation.

use crate::core::sens_finder::game_profiles::{GameId, edpi, game_sens_from_cm360};
use crate::core::sens_finder::history::{
    SavedCandidateSummary, SensAssessmentRecord, TestDurationMode, unix_now,
};
use crate::core::sens_finder::insights::{estimate_confidence, generate_insights};
pub use crate::core::sens_finder::types::{
    CandidateScore, CandidateTelemetry, ClickDrillStats, ConfidenceLevel, ScoreWeights,
    TrackingDrillStats,
};

/// Complete diagnostic report displayed on Stage 4 Results screen.
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct AssessmentReport {
    pub game: GameId,
    pub dpi: f32,
    pub duration_mode: TestDurationMode,
    pub baseline_cm360: f32,
    pub recommended_cm360: f32,
    pub recommended_game_sens: f32,
    pub recommended_edpi: f32,
    pub runner_up_cm360: Option<f32>,
    pub confidence: ConfidenceLevel,
    pub confidence_pct: f32,
    pub candidates: Vec<CandidateScore>,
    pub best_idx: usize,
    pub baseline_idx: usize,
    pub insights: Vec<String>,
    pub insufficient_data: bool,
}

impl AssessmentReport {
    pub fn best(&self) -> Option<&CandidateScore> {
        self.candidates.get(self.best_idx)
    }

    pub fn baseline(&self) -> Option<&CandidateScore> {
        self.candidates.get(self.baseline_idx)
    }

    pub fn to_history_record(&self) -> SensAssessmentRecord {
        let best = self.best();
        let base = self.baseline();
        SensAssessmentRecord {
            unix_secs: unix_now(),
            game: self.game,
            dpi: self.dpi,
            duration_mode: self.duration_mode,
            baseline_cm360: self.baseline_cm360,
            recommended_cm360: self.recommended_cm360,
            recommended_game_sens: self.recommended_game_sens,
            confidence_label: self.confidence.label().to_owned(),
            confidence_pct: self.confidence_pct,
            total_score: best.map_or(0.0, |c| c.total_score),
            baseline_total_score: base.map_or(0.0, |c| c.total_score),
            flick_score: best.map_or(0.0, |c| c.flick_score),
            tracking_score: best.map_or(0.0, |c| c.tracking_score),
            micro_score: best.map_or(0.0, |c| c.micro_score),
            insights: self.insights.clone(),
            candidates: self
                .candidates
                .iter()
                .map(|c| SavedCandidateSummary {
                    cm_per_360: c.cm_per_360,
                    total_score: c.total_score,
                    flick_score: c.flick_score,
                    tracking_score: c.tracking_score,
                    micro_score: c.micro_score,
                })
                .collect(),
        }
    }
}

/// Scores all tested candidates, estimates confidence, and builds behavioral insights.
pub fn build_report(
    game: GameId,
    dpi: f32,
    duration_mode: TestDurationMode,
    baseline_cm360: f32,
    telemetry_list: &[CandidateTelemetry],
    weights: ScoreWeights,
) -> AssessmentReport {
    let valid_candidates: Vec<&CandidateTelemetry> = telemetry_list
        .iter()
        .filter(|c| c.valid_trials > 0)
        .collect();

    if valid_candidates.is_empty() {
        let game_sens = game_sens_from_cm360(dpi, baseline_cm360, game);
        return AssessmentReport {
            game,
            dpi,
            duration_mode,
            baseline_cm360,
            recommended_cm360: baseline_cm360,
            recommended_game_sens: game_sens,
            recommended_edpi: edpi(dpi, game_sens),
            runner_up_cm360: None,
            confidence: ConfidenceLevel::Inconclusive,
            confidence_pct: 0.0,
            candidates: Vec::new(),
            best_idx: 0,
            baseline_idx: 0,
            insights: vec![
                "Not enough valid trial data was collected to form a recommendation.".into(),
            ],
            insufficient_data: true,
        };
    }

    let w_sum = (weights.flick + weights.tracking + weights.micro).max(0.001);
    let wf = weights.flick / w_sum;
    let wt = weights.tracking / w_sum;
    let wm = weights.micro / w_sum;

    let mut scored: Vec<CandidateScore> = valid_candidates
        .iter()
        .map(|t| {
            let flick_score = score_click_drill(&t.flick, false);
            let tracking_score = score_tracking_drill(&t.tracking);
            let micro_score = score_click_drill(&t.micro, true);
            let total_score = flick_score * wf + tracking_score * wt + micro_score * wm;
            let trial_std = std_dev(&t.trial_scores);
            CandidateScore {
                cm_per_360: t.cm_per_360,
                is_baseline: t.is_baseline,
                valid_trials: t.valid_trials,
                flick_score,
                tracking_score,
                micro_score,
                total_score,
                trial_std,
                telemetry: (*t).clone(),
            }
        })
        .collect();

    scored.sort_by(|a, b| a.cm_per_360.total_cmp(&b.cm_per_360));

    let best_idx = scored
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.total_score.total_cmp(&b.total_score))
        .map(|(i, _)| i)
        .unwrap_or(0);

    let baseline_idx = scored
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            (a.cm_per_360 - baseline_cm360)
                .abs()
                .total_cmp(&(b.cm_per_360 - baseline_cm360).abs())
        })
        .map(|(i, _)| i)
        .unwrap_or(0);

    let runner_up = scored
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != best_idx)
        .max_by(|(_, a), (_, b)| a.total_score.total_cmp(&b.total_score))
        .map(|(_, c)| c);

    let best = &scored[best_idx];
    let margin = runner_up.map_or(0.0, |r| (best.total_score - r.total_score).max(0.0));
    let (confidence, confidence_pct) = estimate_confidence(&scored, best_idx, margin);
    let insights = generate_insights(&scored, best_idx, baseline_idx, margin);

    let rec_cm = best.cm_per_360;
    let rec_sens = game_sens_from_cm360(dpi, rec_cm, game);

    AssessmentReport {
        game,
        dpi,
        duration_mode,
        baseline_cm360,
        recommended_cm360: rec_cm,
        recommended_game_sens: rec_sens,
        recommended_edpi: edpi(dpi, rec_sens),
        runner_up_cm360: runner_up.map(|r| r.cm_per_360),
        confidence,
        confidence_pct,
        candidates: scored,
        best_idx,
        baseline_idx,
        insights,
        insufficient_data: false,
    }
}

/// Scores flicking (`is_micro = false`) or micro-adjustments (`is_micro = true`) on 0–100.
pub fn score_click_drill(s: &ClickDrillStats, is_micro: bool) -> f32 {
    if s.attempts == 0 && (s.hits + s.misses) == 0 {
        return 0.0;
    }
    let acc = s.accuracy();
    // Target acquisition speed normalized against realistic human bounds.
    let target_time = if is_micro { 0.42 } else { 0.55 };
    let speed = (target_time / s.avg_acq_time_s.max(0.18)).clamp(0.0, 1.25) / 1.25;
    // Endpoint precision: 0° error = 1.0, >= 4° (micro) / 8° (flick) = 0.0.
    let err_scale = if is_micro { 3.5 } else { 7.5 };
    let precision = (1.0 - s.avg_endpoint_err_deg / err_scale).clamp(0.0, 1.0);
    // Penalize excessive corrections only (small deliberate single correction is fine).
    let corr_control = (1.0 - s.avg_excess_corrections * 0.25).clamp(0.0, 1.0);
    // Consistency from acquisition time std-dev.
    let consistency = (1.0 - s.acq_time_std_s / 0.45).clamp(0.0, 1.0);

    // Accuracy gates speed so spamming fast inaccurate shots cannot dominate.
    let gated_speed = speed * (0.35 + 0.65 * acc);

    let raw = if is_micro {
        acc * 0.36 + precision * 0.26 + corr_control * 0.16 + consistency * 0.12 + gated_speed * 0.10
    } else {
        acc * 0.32 + gated_speed * 0.24 + precision * 0.18 + corr_control * 0.14 + consistency * 0.12
    };
    (raw * 100.0).clamp(0.0, 100.0)
}

/// Scores continuous tracking on 0–100.
pub fn score_tracking_drill(s: &TrackingDrillStats) -> f32 {
    if s.sample_count == 0 || s.active_secs <= 0.05 {
        return 0.0;
    }
    let on_target = s.on_target_ratio();
    let rms_quality = (1.0 - s.rms_err_deg / 9.0).clamp(0.0, 1.0);
    let smoothness = (1.0 - (s.jitter_hz - 2.0).max(0.0) / 10.0).clamp(0.0, 1.0);
    let lag_control = (1.0 - s.avg_directional_lag_deg.abs() / 6.0).clamp(0.0, 1.0);
    let consistency = (1.0 - s.err_std_deg / 5.0).clamp(0.0, 1.0);

    let raw = on_target * 0.34
        + rms_quality * 0.28
        + smoothness * 0.16
        + lag_control * 0.12
        + consistency * 0.10;
    (raw * 100.0).clamp(0.0, 100.0)
}

fn std_dev(values: &[f32]) -> f32 {
    if values.len() < 2 {
        return 0.0;
    }
    let mean = values.iter().sum::<f32>() / values.len() as f32;
    let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / values.len() as f32;
    var.sqrt()
}
