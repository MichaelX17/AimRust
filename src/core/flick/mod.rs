//! Headless Flick Assist & Flick Anatomy telemetry subsystem.
//!
//! Strictly free of `egui` imports: observes `PlayerCamera`, `Target`, `AimingAt`,
//! `TargetHit`, `Miss`, and `TargetExpired` centrally during `GameplaySet::Feedback`.

use bevy::prelude::*;

use crate::core::hit::GameplaySet;
use crate::core::state::AppState;

pub mod config;
pub mod math;
pub mod recorder;
pub mod targeting;
pub mod types;

pub use config::{FlickAssistCfg, FlickAssistPreset, FlickCueCfg};
pub use types::{
    CompletedFlick, FlickOutcome, FlickPhase, FlickSample, FlickSessionData, LiveFlickState,
};

pub struct FlickPlugin;

impl Plugin for FlickPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LiveFlickState>()
            .init_resource::<FlickSessionData>()
            .add_systems(OnEnter(AppState::Countdown), recorder::reset_flick_state)
            .add_systems(
                Update,
                recorder::record_flick_telemetry
                    .in_set(GameplaySet::Feedback)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}
