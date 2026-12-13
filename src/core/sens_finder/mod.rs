//! Adaptive Sensitivity Finder plugin, session state machine, and lifecycle wiring.

pub mod calibration;
pub mod drills;
pub mod game_profiles;
pub mod history;
pub mod insights;
pub mod metrics;
mod metrics_agg;
pub mod optimizer;
pub mod scoring;
pub mod types;

use bevy::prelude::*;

use crate::core::hit::GameplaySet;
use crate::core::input::SensitivityOverride;
use crate::core::state::AppState;
use crate::props::targets::{TargetMaterial, TargetMeshes};

use calibration::{DpiCalibrationState, capture_calibration_motion};
use drills::{
    DrillController, SensFinderTarget, despawn_drill_targets, handle_drill_hits,
    spawn_initial_target, update_tracking_target,
};
use game_profiles::{GameId, cm_per_360, internal_sens_from_cm360};
use history::{
    SensFinderHistory, TestDurationMode, load_history_from_disk, save_history, unix_now,
};
use metrics::{TrialRecorder, sample_trial_metrics};
use optimizer::{DrillKind, GauntletScheduler, TrialSpec};
use scoring::{AssessmentReport, ScoreWeights, build_report};

const TRANSITION_BANNER_SECS: f32 = 1.6;

/// Sub-stage of an individual trial inside `AppState::SensFinderPlaying`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrialStage {
    /// Brief banner shown when switching to a new drill category (Flick / Track / Micro).
    DrillBanner,
    /// Unmeasured familiarization buffer after a sensitivity change.
    Warmup,
    /// Active behavioral telemetry recording.
    Measuring,
}

/// Active diagnostic session state.
#[derive(Resource, Default)]
pub struct SensFinderSession {
    pub active: bool,
    pub game: GameId,
    pub dpi: f32,
    pub baseline_game_sens: f32,
    pub baseline_cm360: f32,
    pub duration_mode: TestDurationMode,
    pub weights: ScoreWeights,
    pub scheduler: Option<GauntletScheduler>,
    pub stage: Option<TrialStage>,
    pub stage_timer: f32,
    pub last_drill: Option<DrillKind>,
    pub latest_report: Option<AssessmentReport>,
    pub report_saved: bool,
}

impl SensFinderSession {
    pub fn start_new(
        &mut self,
        game: GameId,
        dpi: f32,
        baseline_game_sens: f32,
        duration_mode: TestDurationMode,
    ) {
        let dpi = dpi.clamp(100.0, 16000.0);
        let baseline_game_sens = baseline_game_sens.max(0.01);
        let baseline_cm360 = cm_per_360(dpi, baseline_game_sens, game);
        let seed = unix_now().max(1);
        self.active = true;
        self.game = game;
        self.dpi = dpi;
        self.baseline_game_sens = baseline_game_sens;
        self.baseline_cm360 = baseline_cm360;
        self.duration_mode = duration_mode;
        self.weights = ScoreWeights::default();
        self.scheduler = Some(GauntletScheduler::new(duration_mode, baseline_cm360, seed));
        self.stage = Some(TrialStage::DrillBanner);
        self.stage_timer = TRANSITION_BANNER_SECS;
        self.last_drill = None;
        self.latest_report = None;
        self.report_saved = false;
    }

    pub fn current_trial(&self) -> Option<TrialSpec> {
        self.scheduler.as_ref().and_then(|s| s.current_trial())
    }
}

pub struct SensFinderPlugin;

impl Plugin for SensFinderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SensFinderSession>()
            .init_resource::<DpiCalibrationState>()
            .init_resource::<TrialRecorder>()
            .init_resource::<DrillController>()
            .init_resource::<SensFinderHistory>()
            .add_systems(Startup, load_history_startup)
            .add_systems(OnEnter(AppState::SensFinderPlaying), on_enter_playing)
            .add_systems(OnExit(AppState::SensFinderPlaying), on_exit_playing)
            .add_systems(OnEnter(AppState::SensFinderSetup), on_enter_setup)
            .add_systems(OnEnter(AppState::Menu), clear_sens_override)
            .add_systems(Update, capture_calibration_motion.run_if(in_state(AppState::SensFinderSetup)))
            .add_systems(Update, (
                esc_pause_finder.run_if(in_state(AppState::SensFinderPlaying)),
                esc_resume_finder.run_if(in_state(AppState::SensFinderPaused)),
            ))
            .add_systems(Update, (
                update_tracking_target, sample_trial_metrics, handle_drill_hits, tick_gauntlet_session,
            ).chain().in_set(GameplaySet::Scoring).run_if(in_state(AppState::SensFinderPlaying)));
    }
}

fn load_history_startup(mut commands: Commands) {
    commands.insert_resource(load_history_from_disk());
}

fn clear_sens_override(mut sens_override: ResMut<SensitivityOverride>) {
    sens_override.0 = None;
}

fn on_enter_setup(
    mut commands: Commands,
    mut sens_override: ResMut<SensitivityOverride>,
    mut calib: ResMut<DpiCalibrationState>,
    targets: Query<Entity, With<SensFinderTarget>>,
) {
    sens_override.0 = None;
    calib.cancel();
    despawn_drill_targets(&mut commands, &targets);
}

#[allow(clippy::too_many_arguments)]
fn on_enter_playing(
    mut commands: Commands,
    session: Res<SensFinderSession>,
    meshes: Option<Res<TargetMeshes>>,
    material: Option<Res<TargetMaterial>>,
    mut sens_override: ResMut<SensitivityOverride>,
    mut recorder: ResMut<TrialRecorder>,
    mut drill_ctrl: ResMut<DrillController>,
    existing: Query<Entity, With<SensFinderTarget>>,
) {
    if let Some(trial) = session.current_trial() {
        sens_override.0 = Some(internal_sens_from_cm360(session.dpi, trial.cm_per_360));
        if existing.is_empty() {
            drill_ctrl.reset(trial.drill, trial.seed);
            recorder.reset_for_trial(trial.drill);
            if let (Some(meshes), Some(material)) = (meshes, material) {
                spawn_initial_target(&mut commands, &meshes, &material, &mut drill_ctrl);
            }
        }
    }
}

fn on_exit_playing(mut sens_override: ResMut<SensitivityOverride>) {
    sens_override.0 = None;
}

fn esc_pause_finder(
    keys: Res<ButtonInput<KeyCode>>,
    mut recorder: ResMut<TrialRecorder>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        // Invalidate the interrupted slice so paused trials never contaminate candidate data.
        recorder.invalidated = true;
        next_state.set(AppState::SensFinderPaused);
    }
}

fn esc_resume_finder(
    keys: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keys.just_pressed(KeyCode::Escape) {
        next_state.set(AppState::SensFinderPlaying);
    }
}

#[allow(clippy::too_many_arguments)]
fn tick_gauntlet_session(
    mut commands: Commands,
    time: Res<Time>,
    meshes: Option<Res<TargetMeshes>>,
    material: Option<Res<TargetMaterial>>,
    mut session: ResMut<SensFinderSession>,
    mut sens_override: ResMut<SensitivityOverride>,
    mut recorder: ResMut<TrialRecorder>,
    mut drill_ctrl: ResMut<DrillController>,
    mut history: ResMut<SensFinderHistory>,
    existing: Query<Entity, With<SensFinderTarget>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Some(trial) = session.current_trial() else {
        finalize_session(&mut commands, &mut session, &mut history, &existing, &mut next_state);
        return;
    };

    sens_override.0 = Some(internal_sens_from_cm360(session.dpi, trial.cm_per_360));
    session.stage_timer -= time.delta_secs();

    match session.stage {
        Some(TrialStage::DrillBanner) => {
            recorder.measuring = false;
            if session.stage_timer <= 0.0 {
                session.stage = Some(TrialStage::Warmup);
                session.stage_timer = trial.warmup_secs;
                session.last_drill = Some(trial.drill);
            }
        }
        Some(TrialStage::Warmup) => {
            recorder.measuring = false;
            if session.stage_timer <= 0.0 {
                session.stage = Some(TrialStage::Measuring);
                session.stage_timer = trial.active_secs;
                recorder.reset_for_trial(trial.drill);
                recorder.measuring = true;
            }
        }
        Some(TrialStage::Measuring) => {
            recorder.measuring = true;
            if session.stage_timer <= 0.0 {
                recorder.measuring = false;
                let weights = session.weights;
                let next_opt = if let Some(sched) = session.scheduler.as_mut() {
                    if let Some(cand) = sched.candidates.get_mut(trial.candidate_idx) {
                        recorder.flush_into(cand);
                    }
                    sched.advance(weights)
                } else {
                    None
                };
                if let Some(next_trial) = next_opt {
                    recorder.reset_for_trial(next_trial.drill);
                    sens_override.0 =
                        Some(internal_sens_from_cm360(session.dpi, next_trial.cm_per_360));
                    if next_trial.drill != trial.drill {
                        despawn_drill_targets(&mut commands, &existing);
                        drill_ctrl.reset(next_trial.drill, next_trial.seed);
                        if let (Some(meshes), Some(material)) = (meshes, material) {
                            spawn_initial_target(&mut commands, &meshes, &material, &mut drill_ctrl);
                        }
                        session.stage = Some(TrialStage::DrillBanner);
                        session.stage_timer = TRANSITION_BANNER_SECS;
                    } else {
                        drill_ctrl.rng_state = next_trial.seed.max(1);
                        session.stage = Some(TrialStage::Warmup);
                        session.stage_timer = next_trial.warmup_secs;
                    }
                } else {
                    finalize_session(&mut commands, &mut session, &mut history, &existing, &mut next_state);
                }
            }
        }
        None => {
            session.stage = Some(TrialStage::DrillBanner);
            session.stage_timer = TRANSITION_BANNER_SECS;
        }
    }
}

fn finalize_session(
    commands: &mut Commands,
    session: &mut SensFinderSession,
    history: &mut SensFinderHistory,
    existing: &Query<Entity, With<SensFinderTarget>>,
    next_state: &mut NextState<AppState>,
) {
    despawn_drill_targets(commands, existing);
    let telemetry = session.scheduler.as_ref().map(|s| s.candidates.clone()).unwrap_or_default();
    let report = build_report(
        session.game, session.dpi, session.duration_mode, session.baseline_cm360, &telemetry, session.weights,
    );
    if !report.insufficient_data {
        history.push_record(report.to_history_record());
        save_history(history);
        session.report_saved = true;
    }
    session.latest_report = Some(report);
    session.active = false;
    next_state.set(AppState::SensFinderResults);
}
