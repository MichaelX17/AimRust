//! Headless data types for real-time Flick Assist and post-run Flick Anatomy.

use bevy::prelude::*;

/// Kinematic classification of a completed flick attempt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlickOutcome {
    #[default]
    Perfect,
    Overshoot,
    Undershoot,
}

impl FlickOutcome {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Perfect => "Perfect",
            Self::Overshoot => "Overshoot",
            Self::Undershoot => "Undershoot",
        }
    }
}

/// Real-time execution phase of the current flick attempt.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlickPhase {
    #[default]
    Idle,
    InitialFlick,
    MicroCorrecting,
    OnTargetHesitating,
}

/// Single timestamped kinematic sample captured during a flick.
#[derive(Clone, Copy, Debug, Default)]
pub struct FlickSample {
    pub t_ms: f32,
    /// Local angular error `(yaw_deg, pitch_deg)` from crosshair to target center.
    pub err_deg: Vec2,
    /// Normalized progress along approach axis (`1.0` = start, `0.0` = target, `<0` = overshoot).
    pub along_norm: f32,
    /// Signed perpendicular deviation from ideal straight path in degrees.
    pub perp_deg: f32,
    /// Instantaneous crosshair angular speed in deg/s.
    pub speed_deg_s: f32,
    pub on_target: bool,
}

/// Complete kinematic breakdown for one shot/flick in a round.
#[derive(Clone, Debug)]
pub struct CompletedFlick {
    pub index: u32,
    pub round_time_s: f32,
    pub hit: bool,
    pub outcome: FlickOutcome,
    pub start_dist_deg: f32,
    pub flick_duration_ms: f32,
    pub peak_speed_deg_s: f32,
    pub max_deviation_deg: f32,
    pub overshoot_deg: f32,
    pub undershoot_deg: f32,
    pub correction_count: u32,
    pub hesitation_ms: f32,
    pub target_radius_deg: f32,
    pub samples: Vec<FlickSample>,
}

/// Short-lived world-anchored coaching cue emitted when a shot resolves.
#[derive(Clone, Copy, Debug)]
pub struct TransientCue {
    pub world_pos: Vec3,
    pub age_s: f32,
    pub lifetime_s: f32,
    pub outcome: FlickOutcome,
    /// Unit direction of flick travel in camera-local angular space `(yaw, pitch)`.
    pub approach_dir_deg: Vec2,
    pub hit: bool,
}

/// Rolling trail sample stored as a unit world-space aim direction.
#[derive(Clone, Copy, Debug)]
pub struct TrailPoint {
    pub world_dir: Vec3,
    pub age_s: f32,
    pub perp_deg: f32,
}

/// Live in-progress flick being tracked during `AppState::Playing`.
#[derive(Clone, Debug)]
pub struct ActiveFlick {
    pub target: Entity,
    pub target_pos: Vec3,
    pub target_radius_deg: f32,
    pub origin_dir: Vec3,
    pub approach_dir: Vec2,
    pub start_dist_deg: f32,
    pub elapsed_s: f32,
    pub moved_at_s: Option<f32>,
    pub on_target_dwell_s: f32,
    pub max_dwell_s: f32,
    pub peak_speed_deg_s: f32,
    pub current_speed_deg_s: f32,
    pub current_perp_deg: f32,
    pub current_along_deg: f32,
    pub prev_err_deg: Vec2,
    pub phase: FlickPhase,
    pub samples: Vec<FlickSample>,
}

/// Real-time telemetry consumed by `src/core/ui/flick_assist/`.
#[derive(Resource, Default, Debug)]
pub struct LiveFlickState {
    pub active: Option<ActiveFlick>,
    pub next_target: Option<(Entity, Vec3)>,
    pub trail: Vec<TrailPoint>,
    pub cues: Vec<TransientCue>,
    pub last_anchor_dir: Option<Vec3>,
}

impl LiveFlickState {
    pub fn reset(&mut self) {
        self.active = None;
        self.next_target = None;
        self.trail.clear();
        self.cues.clear();
        self.last_anchor_dir = None;
    }
}

/// High-level post-run coaching diagnosis derived from session flick kinematics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FlickDiagnosis {
    #[default]
    InsufficientData,
    Balanced,
    Overshooting,
    Undershooting,
    CurvedPaths,
    HighHesitation,
    SlowFlicks,
}

impl FlickDiagnosis {
    pub const fn headline(self) -> &'static str {
        match self {
            Self::InsufficientData => "Not enough flicks for diagnosis",
            Self::Balanced => "Balanced flicks — crisp stops & clean timing",
            Self::Overshooting => "Overshooting past targets on fast flicks",
            Self::Undershooting => "Stopping short before reaching targets",
            Self::CurvedPaths => "Curved flick trajectories off the straight line",
            Self::HighHesitation => "High pre-shot hesitation while on target",
            Self::SlowFlicks => "Gradual dragging instead of decisive initial flicks",
        }
    }

    pub const fn suggestion(self) -> &'static str {
        match self {
            Self::InsufficientData => "Complete a few shots in a Click task to unlock coaching insights.",
            Self::Balanced => "Push pace slightly faster while keeping your stop control intact.",
            Self::Overshooting => "Try Landing Zone Ring + Overshoot Marker in Flick Assist.",
            Self::Undershooting => "Try Landing Zone Ring + Micro-Correction Halo in Flick Assist.",
            Self::CurvedPaths => "Try Path Line + Live Trail + Deviation Cue in Flick Assist.",
            Self::HighHesitation => "Try Shot Timing Ring + Hesitation Alert in Flick Assist.",
            Self::SlowFlicks => "Try Speed Gauge + Path Line to commit faster on the initial flick.",
        }
    }
}

/// Per-round recorded flick history and cached aggregates for the Results screen.
#[derive(Resource, Default, Debug)]
pub struct FlickSessionData {
    pub flicks: Vec<CompletedFlick>,
    pub perfect_count: u32,
    pub overshoot_count: u32,
    pub undershoot_count: u32,
    pub avg_flick_ms: f32,
    pub avg_hesitation_ms: f32,
    pub avg_deviation_deg: f32,
    pub avg_corrections: f32,
    pub diagnosis: FlickDiagnosis,
}

impl FlickSessionData {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn push(&mut self, flick: CompletedFlick) {
        self.flicks.push(flick);
        self.recompute_aggregates();
    }

    fn recompute_aggregates(&mut self) {
        let n = self.flicks.len() as f32;
        if n <= 0.0 {
            self.diagnosis = FlickDiagnosis::InsufficientData;
            return;
        }
        let mut perfect = 0u32;
        let mut over = 0u32;
        let mut under = 0u32;
        let mut sum_ms = 0.0f32;
        let mut sum_hes = 0.0f32;
        let mut sum_dev = 0.0f32;
        let mut sum_corr = 0.0f32;
        let mut sum_peak_spd = 0.0f32;

        for f in &self.flicks {
            match f.outcome {
                FlickOutcome::Perfect => perfect += 1,
                FlickOutcome::Overshoot => over += 1,
                FlickOutcome::Undershoot => under += 1,
            }
            sum_ms += f.flick_duration_ms;
            sum_hes += f.hesitation_ms;
            sum_dev += f.max_deviation_deg;
            sum_corr += f.correction_count as f32;
            sum_peak_spd += f.peak_speed_deg_s;
        }

        self.perfect_count = perfect;
        self.overshoot_count = over;
        self.undershoot_count = under;
        self.avg_flick_ms = sum_ms / n;
        self.avg_hesitation_ms = sum_hes / n;
        self.avg_deviation_deg = sum_dev / n;
        self.avg_corrections = sum_corr / n;
        self.diagnosis = super::math::diagnose_session(
            self.flicks.len(),
            over as f32 / n,
            under as f32 / n,
            self.avg_deviation_deg,
            self.avg_hesitation_ms,
            sum_peak_spd / n,
        );
    }
}
