use bevy::prelude::*;

use crate::core::hit::GameplaySet;
use crate::core::state::AppState;

/// Chosen round length in seconds.
#[derive(Resource)]
pub struct RoundDuration(pub u32);

impl Default for RoundDuration {
    fn default() -> Self {
        Self(60)
    }
}

/// Round clock; ticks only while playing.
#[derive(Resource, Default)]
pub struct RoundTimer {
    pub duration: f32,
    pub remaining: f32,
    pub doa_failed: bool,
}

#[derive(Resource)]
pub struct Countdown {
    pub remaining: f32,
}

impl Default for Countdown {
    fn default() -> Self {
        Self { remaining: 3.0 }
    }
}

pub struct RoundPlugin;

impl Plugin for RoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RoundDuration>()
            .init_resource::<RoundTimer>()
            .init_resource::<Countdown>()
            .add_systems(OnEnter(AppState::Countdown), start_round)
            .add_systems(OnEnter(AppState::Resuming), start_resume_countdown)
            .add_systems(Update, tick_countdown.run_if(in_countdown))
            .add_systems(
                Update,
                tick_round
                    .in_set(GameplaySet::RoundTick)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

pub fn in_countdown(state: Res<State<AppState>>) -> bool {
    matches!(*state.get(), AppState::Countdown | AppState::Resuming)
}

fn start_round(
    duration: Res<RoundDuration>,
    mut timer: ResMut<RoundTimer>,
    mut countdown: ResMut<Countdown>,
) {
    timer.duration = duration.0 as f32;
    timer.remaining = duration.0 as f32;
    timer.doa_failed = false;
    countdown.remaining = 3.0;
}

/// Starts a fresh 3-second readiness countdown when resuming from Pause without resetting timer or score.
fn start_resume_countdown(mut countdown: ResMut<Countdown>) {
    countdown.remaining = 3.0;
}

fn tick_countdown(
    time: Res<Time>,
    mut countdown: ResMut<Countdown>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    countdown.remaining -= time.delta_secs();
    if countdown.remaining <= 0.0 {
        next_state.set(AppState::Playing);
    }
}

fn tick_round(
    time: Res<Time>,
    mut timer: ResMut<RoundTimer>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if timer.remaining <= 0.0 {
        return;
    }
    timer.remaining = (timer.remaining - time.delta_secs()).max(0.0);
    if timer.remaining <= 0.0 {
        next_state.set(AppState::Results);
    }
}
