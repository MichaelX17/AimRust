//! Persistent configuration for Flick Assist visual coaching cues (`settings.toml`).

use serde::{Deserialize, Serialize};

/// Enable state and per-cue opacity multiplier for a single Flick Assist visualization.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FlickCueCfg {
    pub enabled: bool,
    pub opacity: f32,
}

impl Default for FlickCueCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            opacity: 0.80,
        }
    }
}

impl FlickCueCfg {
    pub const fn new(enabled: bool, opacity: f32) -> Self {
        Self { enabled, opacity }
    }

    pub fn sanitized(self) -> Self {
        Self {
            enabled: self.enabled,
            opacity: if self.opacity.is_finite() {
                self.opacity.clamp(0.10, 1.0)
            } else {
                0.80
            },
        }
    }
}

/// Curated one-click presets for Flick Assist overlays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlickAssistPreset {
    Beginner,
    PathFocus,
    StopAndMicro,
    Timing,
    Full,
}

impl FlickAssistPreset {
    pub const ALL: [Self; 5] = [
        Self::Beginner,
        Self::PathFocus,
        Self::StopAndMicro,
        Self::Timing,
        Self::Full,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Beginner => "Beginner",
            Self::PathFocus => "Path Focus",
            Self::StopAndMicro => "Stop & Micro",
            Self::Timing => "Timing",
            Self::Full => "Full",
        }
    }
}

/// All Flick Assist settings persisted under `[flick_assist]` in `settings.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FlickAssistCfg {
    pub enabled: bool,
    pub global_opacity: f32,
    pub path_line: FlickCueCfg,
    pub live_trail: FlickCueCfg,
    pub deviation_cue: FlickCueCfg,
    pub landing_zone_ring: FlickCueCfg,
    pub micro_correct_halo: FlickCueCfg,
    pub speed_gauge: FlickCueCfg,
    pub overshoot_marker: FlickCueCfg,
    pub shot_timing_ring: FlickCueCfg,
    pub hesitation_icon: FlickCueCfg,
    pub next_target_chain: FlickCueCfg,
    pub hesitation_threshold_ms: f32,
    pub landing_zone_scale: f32,
}

impl Default for FlickAssistCfg {
    fn default() -> Self {
        Self {
            enabled: false,
            global_opacity: 0.75,
            path_line: FlickCueCfg::new(true, 0.70),
            live_trail: FlickCueCfg::new(true, 0.85),
            deviation_cue: FlickCueCfg::new(true, 0.80),
            landing_zone_ring: FlickCueCfg::new(true, 0.65),
            micro_correct_halo: FlickCueCfg::new(true, 0.75),
            speed_gauge: FlickCueCfg::new(false, 0.75),
            overshoot_marker: FlickCueCfg::new(true, 0.90),
            shot_timing_ring: FlickCueCfg::new(true, 0.85),
            hesitation_icon: FlickCueCfg::new(true, 0.90),
            next_target_chain: FlickCueCfg::new(false, 0.50),
            hesitation_threshold_ms: 120.0,
            landing_zone_scale: 1.8,
        }
    }
}

impl FlickAssistCfg {
    /// Combined opacity for a cue (`0.0` if disabled).
    pub fn cue_alpha(&self, cue: FlickCueCfg) -> f32 {
        if !cue.enabled {
            return 0.0;
        }
        (self.global_opacity.clamp(0.10, 1.0) * cue.opacity.clamp(0.10, 1.0)).clamp(0.0, 1.0)
    }

    /// Clamps all numeric fields to safe finite ranges.
    pub fn sanitized(self) -> Self {
        Self {
            enabled: self.enabled,
            global_opacity: if self.global_opacity.is_finite() {
                self.global_opacity.clamp(0.10, 1.0)
            } else {
                0.75
            },
            path_line: self.path_line.sanitized(),
            live_trail: self.live_trail.sanitized(),
            deviation_cue: self.deviation_cue.sanitized(),
            landing_zone_ring: self.landing_zone_ring.sanitized(),
            micro_correct_halo: self.micro_correct_halo.sanitized(),
            speed_gauge: self.speed_gauge.sanitized(),
            overshoot_marker: self.overshoot_marker.sanitized(),
            shot_timing_ring: self.shot_timing_ring.sanitized(),
            hesitation_icon: self.hesitation_icon.sanitized(),
            next_target_chain: self.next_target_chain.sanitized(),
            hesitation_threshold_ms: if self.hesitation_threshold_ms.is_finite() {
                self.hesitation_threshold_ms.clamp(50.0, 400.0)
            } else {
                120.0
            },
            landing_zone_scale: if self.landing_zone_scale.is_finite() {
                self.landing_zone_scale.clamp(1.2, 3.0)
            } else {
                1.8
            },
        }
    }

    /// Applies a curated preset while keeping `enabled` and tuning sliders intact.
    pub fn apply_preset(&mut self, preset: FlickAssistPreset) {
        let flags = match preset {
            FlickAssistPreset::Beginner => [true, true, false, true, false, false, true, true, true, false],
            FlickAssistPreset::PathFocus => [true, true, true, false, false, false, false, false, false, true],
            FlickAssistPreset::StopAndMicro => [false, true, false, true, true, true, true, false, false, false],
            FlickAssistPreset::Timing => [false, false, false, false, false, true, true, true, true, false],
            FlickAssistPreset::Full => [true; 10],
        };
        self.path_line.enabled = flags[0];
        self.live_trail.enabled = flags[1];
        self.deviation_cue.enabled = flags[2];
        self.landing_zone_ring.enabled = flags[3];
        self.micro_correct_halo.enabled = flags[4];
        self.speed_gauge.enabled = flags[5];
        self.overshoot_marker.enabled = flags[6];
        self.shot_timing_ring.enabled = flags[7];
        self.hesitation_icon.enabled = flags[8];
        self.next_target_chain.enabled = flags[9];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::Settings;

    #[test]
    fn flick_assist_defaults_off_and_roundtrips_toml() {
        let empty: Settings = toml::from_str("").expect("empty toml should deserialize");
        assert!(!empty.flick_assist.enabled);
        assert!((empty.flick_assist.global_opacity - 0.75).abs() < 1e-4);

        let mut custom = Settings::default();
        custom.flick_assist.enabled = true;
        custom.flick_assist.apply_preset(FlickAssistPreset::Full);
        custom.flick_assist.hesitation_threshold_ms = 165.0;

        let encoded = toml::to_string_pretty(&custom).expect("serialize settings");
        let decoded: Settings = toml::from_str(&encoded).expect("deserialize settings");
        assert_eq!(decoded.flick_assist, custom.flick_assist);
    }
}
