//! Core telemetry & scoring data types for the Adaptive Sensitivity Finder.

/// Configurable category weights (default 35% Flick / 35% Track / 30% Micro-adjust).
#[derive(Clone, Copy, Debug)]
pub struct ScoreWeights {
    pub flick: f32,
    pub tracking: f32,
    pub micro: f32,
}

impl Default for ScoreWeights {
    fn default() -> Self {
        Self { flick: 0.35, tracking: 0.35, micro: 0.30 }
    }
}

/// Aggregated flicking or micro-adjustment trial telemetry.
#[derive(Clone, Debug, Default)]
pub struct ClickDrillStats {
    pub attempts: u32,
    pub hits: u32,
    pub misses: u32,
    pub avg_init_move_s: f32,
    pub avg_acq_time_s: f32,
    pub avg_endpoint_err_deg: f32,
    pub avg_overshoot_deg: f32,
    pub avg_undershoot_deg: f32,
    pub avg_corrections: f32,
    pub avg_excess_corrections: f32,
    pub acq_time_std_s: f32,
}

impl ClickDrillStats {
    pub fn accuracy(&self) -> f32 {
        let shots = self.hits + self.misses;
        if shots == 0 { 0.0 } else { (self.hits as f32 / shots as f32).clamp(0.0, 1.0) }
    }
}

/// Aggregated continuous tracking telemetry.
#[derive(Clone, Debug, Default)]
pub struct TrackingDrillStats {
    pub sample_count: u32,
    pub active_secs: f32,
    pub on_target_secs: f32,
    pub avg_err_deg: f32,
    pub rms_err_deg: f32,
    pub avg_vel_deg_s: f32,
    pub avg_accel_deg_s2: f32,
    pub avg_directional_lag_deg: f32,
    pub jitter_hz: f32,
    pub err_std_deg: f32,
}

impl TrackingDrillStats {
    pub fn on_target_ratio(&self) -> f32 {
        if self.active_secs <= 0.001 { 0.0 } else { (self.on_target_secs / self.active_secs).clamp(0.0, 1.0) }
    }
}

/// Complete behavioral telemetry collected for a single candidate `cm/360°`.
#[derive(Clone, Debug, Default)]
pub struct CandidateTelemetry {
    pub cm_per_360: f32,
    pub is_baseline: bool,
    pub valid_trials: u32,
    pub flick: ClickDrillStats,
    pub tracking: TrackingDrillStats,
    pub micro: ClickDrillStats,
    pub trial_scores: Vec<f32>,
}

/// Evaluated scores for one candidate sensitivity (0–100 scale).
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct CandidateScore {
    pub cm_per_360: f32,
    pub is_baseline: bool,
    pub valid_trials: u32,
    pub flick_score: f32,
    pub tracking_score: f32,
    pub micro_score: f32,
    pub total_score: f32,
    pub trial_std: f32,
    pub telemetry: CandidateTelemetry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfidenceLevel {
    High,
    Medium,
    Low,
    Inconclusive,
}

impl ConfidenceLevel {
    pub const fn label(self) -> &'static str {
        match self {
            Self::High => "High Confidence",
            Self::Medium => "Moderate Confidence",
            Self::Low => "Low Confidence",
            Self::Inconclusive => "Inconclusive / Tie",
        }
    }

    pub const fn summary(self) -> &'static str {
        match self {
            Self::High => "Strong, repeatable advantage across drills and repeated trials.",
            Self::Medium => "Consistent lead overall; an extended run can refine it further.",
            Self::Low => "Limited separation or higher variance between trials.",
            Self::Inconclusive => "Top sensitivities performed nearly identically; either is suitable.",
        }
    }
}
