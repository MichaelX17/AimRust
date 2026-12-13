//! Coarse-to-fine adaptive sensitivity candidate scheduler.
//!
//! Runs blinded, counterbalanced trials across Flicking, Tracking, and Micro-Adjustments,
//! progressing through Exploration -> Comparison -> Fine-Tuning -> Validation.

use crate::core::sens_finder::game_profiles::clamp_cm360;
use crate::core::sens_finder::history::TestDurationMode;
use crate::core::sens_finder::scoring::{
    CandidateTelemetry, ScoreWeights, score_click_drill, score_tracking_drill,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrillKind {
    Flick,
    Tracking,
    MicroAdjust,
}

impl DrillKind {
    pub const ALL: [DrillKind; 3] = [DrillKind::Flick, DrillKind::Tracking, DrillKind::MicroAdjust];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Flick => "Flicking",
            Self::Tracking => "Tracking",
            Self::MicroAdjust => "Micro-Adjustments",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Flick => "Snap quickly to each target and stop cleanly.",
            Self::Tracking => "Keep your crosshair smoothly on the moving target.",
            Self::MicroAdjust => "Precision click small closely-spaced targets.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchPhase { Exploration, FineTuning, Validation, Complete }

impl SearchPhase {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Exploration => "Phase 1 · Exploration",
            Self::FineTuning => "Phase 2 · Fine-Tuning",
            Self::Validation => "Phase 3 · Validation",
            Self::Complete => "Complete",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct TrialSpec {
    pub phase: SearchPhase,
    pub candidate_idx: usize,
    pub cm_per_360: f32,
    pub drill: DrillKind,
    pub warmup_secs: f32,
    pub active_secs: f32,
    pub seed: u64,
}

#[derive(Clone, Debug)]
struct PhaseTiming {
    warmup_secs: f32,
    explore_secs: f32,
    fine_secs: f32,
    validate_secs: f32,
    coarse_multipliers: &'static [f32],
    fine_offsets: &'static [f32],
    validation_repeats: usize,
}

fn timing_for_mode(mode: TestDurationMode) -> PhaseTiming {
    match mode {
        TestDurationMode::Quick3Min => PhaseTiming {
            warmup_secs: 1.5, explore_secs: 7.0, fine_secs: 7.0, validate_secs: 7.0,
            coarse_multipliers: &[0.74, 0.87, 1.00, 1.15, 1.32], fine_offsets: &[-0.06, 0.06], validation_repeats: 0,
        },
        TestDurationMode::Extended5Min => PhaseTiming {
            warmup_secs: 2.0, explore_secs: 10.0, fine_secs: 9.0, validate_secs: 8.5,
            coarse_multipliers: &[0.72, 0.86, 1.00, 1.16, 1.34], fine_offsets: &[-0.07, 0.07], validation_repeats: 1,
        },
        TestDurationMode::Deep10Min => PhaseTiming {
            warmup_secs: 2.0, explore_secs: 13.0, fine_secs: 13.0, validate_secs: 14.0,
            coarse_multipliers: &[0.65, 0.76, 0.88, 1.00, 1.14, 1.30, 1.48], fine_offsets: &[-0.08, -0.04, 0.04], validation_repeats: 2,
        },
    }
}

/// Deterministic coarse-to-fine trial queue and candidate pool.
#[derive(Clone, Debug)]
pub struct GauntletScheduler {
    pub baseline_cm360: f32,
    pub phase: SearchPhase,
    pub candidates: Vec<CandidateTelemetry>,
    queue: Vec<TrialSpec>,
    cursor: usize,
    seed: u64,
    timing: PhaseTiming,
}

impl GauntletScheduler {
    pub fn new(mode: TestDurationMode, baseline_cm360: f32, seed: u64) -> Self {
        let baseline_cm360 = clamp_cm360(baseline_cm360);
        let timing = timing_for_mode(mode);
        let mut candidates = Vec::new();
        for &mult in timing.coarse_multipliers {
            let cm = clamp_cm360(baseline_cm360 * mult);
            let is_baseline = (mult - 1.0).abs() < 0.001;
            candidates.push(CandidateTelemetry {
                cm_per_360: cm,
                is_baseline,
                ..Default::default()
            });
        }

        let mut sched = Self {
            baseline_cm360,
            phase: SearchPhase::Exploration,
            candidates,
            queue: Vec::new(),
            cursor: 0,
            seed,
            timing,
        };
        let indices: Vec<usize> = (0..sched.candidates.len()).collect();
        sched.enqueue_block(
            SearchPhase::Exploration,
            &indices,
            sched.timing.explore_secs,
        );
        sched
    }

    pub fn current_trial(&self) -> Option<TrialSpec> {
        self.queue.get(self.cursor).copied()
    }

    pub fn completed_trials(&self) -> usize {
        self.cursor
    }

    /// Estimated total trials across all phases (for smooth HUD progress bar).
    pub fn estimated_total_trials(&self) -> usize {
        let explore = self.timing.coarse_multipliers.len() * 3;
        let fine = self.timing.fine_offsets.len() * 3;
        let val = self.timing.validation_repeats * 2 * 3;
        (explore + fine + val).max(self.queue.len())
    }

    pub fn progress_fraction(&self) -> f32 {
        let total = self.estimated_total_trials().max(1);
        (self.cursor as f32 / total as f32).clamp(0.0, 1.0)
    }

    /// Advances to the next trial, triggering Fine-Tuning and Validation phases as each block ends.
    pub fn advance(&mut self, weights: ScoreWeights) -> Option<TrialSpec> {
        self.cursor += 1;
        if self.cursor < self.queue.len() {
            return self.current_trial();
        }

        match self.phase {
            SearchPhase::Exploration => {
                self.phase = SearchPhase::FineTuning;
                let fine_indices = self.spawn_fine_candidates(weights);
                self.enqueue_block(SearchPhase::FineTuning, &fine_indices, self.timing.fine_secs);
                if self.cursor < self.queue.len() {
                    return self.current_trial();
                }
                self.enter_validation_or_finish(weights)
            }
            SearchPhase::FineTuning => self.enter_validation_or_finish(weights),
            SearchPhase::Validation | SearchPhase::Complete => {
                self.phase = SearchPhase::Complete;
                None
            }
        }
    }

    fn enter_validation_or_finish(&mut self, weights: ScoreWeights) -> Option<TrialSpec> {
        if self.timing.validation_repeats == 0 {
            self.phase = SearchPhase::Complete;
            return None;
        }
        self.phase = SearchPhase::Validation;
        let top2 = self.top_candidate_indices(weights, 2);
        for _ in 0..self.timing.validation_repeats {
            self.enqueue_block(SearchPhase::Validation, &top2, self.timing.validate_secs);
        }
        if self.cursor < self.queue.len() {
            self.current_trial()
        } else {
            self.phase = SearchPhase::Complete;
            None
        }
    }

    fn spawn_fine_candidates(&mut self, weights: ScoreWeights) -> Vec<usize> {
        let top = self.top_candidate_indices(weights, 1);
        let best_cm = top
            .first()
            .and_then(|&idx| self.candidates.get(idx))
            .map_or(self.baseline_cm360, |c| c.cm_per_360);

        let mut added = Vec::new();
        for &offset in self.timing.fine_offsets {
            let cm = clamp_cm360(best_cm * (1.0 + offset));
            if let Some(existing) = self.candidates.iter().position(|c| (c.cm_per_360 - cm).abs() < 0.5) {
                added.push(existing);
            } else {
                let idx = self.candidates.len();
                self.candidates.push(CandidateTelemetry { cm_per_360: cm, is_baseline: false, ..Default::default() });
                added.push(idx);
            }
        }
        added
    }

    fn top_candidate_indices(&self, weights: ScoreWeights, count: usize) -> Vec<usize> {
        let mut ranked: Vec<(usize, f32)> = self
            .candidates
            .iter()
            .enumerate()
            .filter(|(_, c)| c.valid_trials > 0)
            .map(|(i, c)| {
                let f = score_click_drill(&c.flick, false);
                let t = score_tracking_drill(&c.tracking);
                let m = score_click_drill(&c.micro, true);
                let total = f * weights.flick + t * weights.tracking + m * weights.micro;
                (i, total)
            })
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        ranked.into_iter().take(count).map(|(i, _)| i).collect()
    }

    fn enqueue_block(&mut self, phase: SearchPhase, candidate_indices: &[usize], active_secs: f32) {
        for (drill_idx, &drill) in DrillKind::ALL.iter().enumerate() {
            let mut order = candidate_indices.to_vec();
            deterministic_shuffle(&mut order, self.seed.wrapping_add((drill_idx as u64 + 1) * 9973));
            for (slot, candidate_idx) in order.into_iter().enumerate() {
                let cm = self.candidates.get(candidate_idx).map_or(self.baseline_cm360, |c| c.cm_per_360);
                let trial_seed = self.seed.wrapping_mul(6364136223846793005)
                    .wrapping_add((self.queue.len() as u64).wrapping_mul(1442695040888963407))
                    .wrapping_add((slot as u64 + 1).wrapping_mul(31));
                self.queue.push(TrialSpec {
                    phase, candidate_idx, cm_per_360: cm, drill,
                    warmup_secs: self.timing.warmup_secs, active_secs, seed: trial_seed,
                });
            }
        }
    }
}

fn deterministic_shuffle(items: &mut [usize], mut state: u64) {
    if items.len() < 2 { return; }
    for i in (1..items.len()).rev() {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let j = ((state >> 33) as usize) % (i + 1);
        items.swap(i, j);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scheduler_runs_all_phases_to_completion() {
        for mode in TestDurationMode::ALL {
            let mut sched = GauntletScheduler::new(mode, 40.0, 42);
            let mut steps = 0usize;
            while let Some(trial) = sched.current_trial() {
                if let Some(cand) = sched.candidates.get_mut(trial.candidate_idx) {
                    cand.valid_trials += 1;
                    cand.flick.attempts += 5;
                    cand.flick.hits += 4;
                    cand.flick.avg_acq_time_s = 0.45;
                }
                steps += 1;
                sched.advance(ScoreWeights::default());
                assert!(steps < 100);
            }
            assert_eq!(sched.phase, SearchPhase::Complete);
            assert!(steps >= 21);
        }
    }
}
