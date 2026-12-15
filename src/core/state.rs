use bevy::prelude::*;

// Other variants are entered by later tasks.
#[allow(dead_code)]
#[derive(States, Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AppState {
    #[default]
    Menu,
    Appearance,
    Settings,
    TaskSelect,
    TimeSelect,
    Countdown,
    Resuming,
    Playing,
    Paused,
    Results,
    SensFinderSetup,
    SensFinderPlaying,
    SensFinderPaused,
    SensFinderResults,
}
