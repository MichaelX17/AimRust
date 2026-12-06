use std::time::Duration;

use bevy::prelude::*;

/// Runtime ADS cadence, recoil accumulation, and viewmodel kick timers.
#[derive(Resource, Debug, Clone)]
pub struct HeadhunterAdsState {
    pub is_ads: bool,
    pub fire_cooldown: Timer,
    pub current_recoil_pitch: f32,
    pub current_recoil_yaw: f32,
    pub gun_kick_timer: Timer,
}

impl Default for HeadhunterAdsState {
    fn default() -> Self {
        let mut fire_cooldown = Timer::from_seconds(0.25, TimerMode::Once);
        fire_cooldown.tick(Duration::from_secs(1));
        let mut gun_kick_timer = Timer::from_seconds(0.18, TimerMode::Once);
        gun_kick_timer.tick(Duration::from_secs(1));
        Self {
            is_ads: false,
            fire_cooldown,
            current_recoil_pitch: 0.0,
            current_recoil_yaw: 0.0,
            gun_kick_timer,
        }
    }
}
