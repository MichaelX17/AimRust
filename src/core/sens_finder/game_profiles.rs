//! Game sensitivity profiles and universal cm/360° conversion math.
//!
//! AimRust's internal camera uses `BASE_DEG_PER_COUNT = 0.022` degrees per mouse count
//! at `sens = 1.0`. Every candidate sensitivity in the Adaptive Sensitivity Finder is
//! represented in physical `cm/360°` so recommendations are game-agnostic and can be
//! converted accurately to any supported title.

use serde::{Deserialize, Serialize};

use crate::core::input::BASE_DEG_PER_COUNT;

/// Centimeters per inch.
pub const CM_PER_INCH: f32 = 2.54;
/// Minimum clamped cm/360° (very fast).
pub const MIN_CM_PER_360: f32 = 8.0;
/// Maximum clamped cm/360° (very slow).
pub const MAX_CM_PER_360: f32 = 120.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GameId {
    #[default]
    Valorant,
    Cs2,
    ApexLegends,
}

impl GameId {
    pub const ALL: [GameId; 3] = [GameId::Valorant, GameId::Cs2, GameId::ApexLegends];

    pub const fn profile(self) -> GameProfile {
        match self {
            GameId::Valorant => GameProfile {
                id: GameId::Valorant,
                name: "Valorant",
                short_name: "VAL",
                yaw_deg_per_count: 0.07,
                default_sens: 0.35,
                default_fov_h: 103.0,
                uses_edpi: true,
                fov_note: "Valorant locks 103° horizontal FOV (16:9). AimRust defaults to 103°.",
            },
            GameId::Cs2 => GameProfile {
                id: GameId::Cs2,
                name: "Counter-Strike 2",
                short_name: "CS2",
                yaw_deg_per_count: 0.022,
                default_sens: 1.0,
                default_fov_h: 106.26,
                uses_edpi: true,
                fov_note: "CS2 uses m_yaw 0.022 and ~106.3° horizontal FOV on 16:9.",
            },
            GameId::ApexLegends => GameProfile {
                id: GameId::ApexLegends,
                name: "Apex Legends",
                short_name: "APEX",
                yaw_deg_per_count: 0.022,
                default_sens: 1.4,
                default_fov_h: 110.0,
                uses_edpi: true,
                fov_note: "Apex uses Source yaw 0.022; perceived speed varies with FOV & ADS.",
            },
        }
    }

    pub const fn name(self) -> &'static str {
        self.profile().name
    }

    /// Sensitivity slider bounds appropriate for this game's yaw scale.
    pub const fn sens_range(self) -> std::ops::RangeInclusive<f32> {
        match self {
            GameId::Valorant => 0.03..=3.15,
            GameId::Cs2 | GameId::ApexLegends => 0.10..=10.0,
        }
    }

    /// Decimal precision typically used for this game's sensitivity value.
    pub const fn sens_decimals(self) -> usize {
        match self {
            GameId::Valorant => 3,
            GameId::Cs2 | GameId::ApexLegends => 2,
        }
    }

    /// Concise yaw-scale hint for the Settings UI.
    pub const fn yaw_hint(self) -> &'static str {
        match self {
            GameId::Valorant => "yaw 0.070 · 3.18x CS2",
            GameId::Cs2 => "m_yaw 0.022",
            GameId::ApexLegends => "Source yaw 0.022",
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub struct GameProfile {
    pub id: GameId,
    pub name: &'static str,
    pub short_name: &'static str,
    /// Degrees rotated per mouse count at in-game sensitivity 1.0.
    pub yaw_deg_per_count: f32,
    pub default_sens: f32,
    pub default_fov_h: f32,
    pub uses_edpi: bool,
    pub fov_note: &'static str,
}

/// Computes physical `cm/360°` from mouse DPI and game sensitivity.
pub fn cm_per_360(dpi: f32, game_sens: f32, game: GameId) -> f32 {
    let dpi = dpi.max(50.0);
    let sens = game_sens.max(0.0001);
    let yaw = game.profile().yaw_deg_per_count;
    (CM_PER_INCH * 360.0) / (dpi * sens * yaw)
}

/// Computes the in-game sensitivity required to achieve `cm360` at `dpi`.
pub fn game_sens_from_cm360(dpi: f32, cm360: f32, game: GameId) -> f32 {
    let dpi = dpi.max(50.0);
    let cm360 = cm360.clamp(MIN_CM_PER_360, MAX_CM_PER_360);
    let yaw = game.profile().yaw_deg_per_count;
    (CM_PER_INCH * 360.0) / (dpi * cm360 * yaw)
}

/// Computes AimRust's internal `Settings.sens` value that produces exact physical `cm360`.
pub fn internal_sens_from_cm360(dpi: f32, cm360: f32) -> f32 {
    let dpi = dpi.max(50.0);
    let cm360 = cm360.clamp(MIN_CM_PER_360, MAX_CM_PER_360);
    (CM_PER_INCH * 360.0) / (dpi * cm360 * BASE_DEG_PER_COUNT)
}

/// Computes physical `cm/360°` from AimRust's internal sensitivity at `dpi`.
pub fn cm_per_360_from_internal(dpi: f32, internal_sens: f32) -> f32 {
    let dpi = dpi.max(50.0);
    let sens = internal_sens.max(0.0001);
    (CM_PER_INCH * 360.0) / (dpi * sens * BASE_DEG_PER_COUNT)
}

/// Converts AimRust's internal (0.022 yaw) sensitivity to an equivalent in-game sensitivity.
pub fn game_sens_from_internal(internal_sens: f32, game: GameId) -> f32 {
    let sens = internal_sens.max(0.0001);
    let yaw = game.profile().yaw_deg_per_count;
    sens * (BASE_DEG_PER_COUNT / yaw)
}

/// Converts an in-game sensitivity to AimRust's internal (0.022 yaw) sensitivity.
pub fn internal_sens_from_game(game_sens: f32, game: GameId) -> f32 {
    let sens = game_sens.max(0.0001);
    let yaw = game.profile().yaw_deg_per_count;
    sens * (yaw / BASE_DEG_PER_COUNT)
}

/// Effective DPI (`DPI * game_sens`).
pub fn edpi(dpi: f32, game_sens: f32) -> f32 {
    dpi.max(50.0) * game_sens.max(0.0)
}

/// Clamps a physical `cm/360°` into safe diagnostic bounds.
pub fn clamp_cm360(cm360: f32) -> f32 {
    if !cm360.is_finite() {
        35.0
    } else {
        cm360.clamp(MIN_CM_PER_360, MAX_CM_PER_360)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valorant_cm360_roundtrip() {
        // 800 DPI, 0.35 Valorant sens => 914.4 / (800 * 0.35 * 0.07) = 46.653 cm/360
        let cm = cm_per_360(800.0, 0.35, GameId::Valorant);
        assert!((cm - 46.65306).abs() < 0.01, "got {cm}");
        let back = game_sens_from_cm360(800.0, cm, GameId::Valorant);
        assert!((back - 0.35).abs() < 0.0001, "got {back}");
    }

    #[test]
    fn cs2_and_apex_match_source_yaw() {
        let cs2 = cm_per_360(800.0, 1.0, GameId::Cs2);
        let apex = cm_per_360(800.0, 1.0, GameId::ApexLegends);
        let internal = cm_per_360_from_internal(800.0, 1.0);
        assert!((cs2 - 51.95454).abs() < 0.01);
        assert!((cs2 - apex).abs() < 0.0001);
        assert!((cs2 - internal).abs() < 0.0001);
    }

    #[test]
    fn internal_conversion_preserves_physical_distance() {
        let cm = cm_per_360(1600.0, 0.25, GameId::Valorant);
        let internal = internal_sens_from_cm360(1600.0, cm);
        let check = cm_per_360_from_internal(1600.0, internal);
        assert!((cm - check).abs() < 0.01);
    }

    #[test]
    fn direct_game_internal_roundtrip_preserves_cm360() {
        for game in GameId::ALL {
            let game_sens = game.profile().default_sens;
            let internal = internal_sens_from_game(game_sens, game);
            let back = game_sens_from_internal(internal, game);
            assert!((back - game_sens).abs() < 1e-4, "{game:?}: got {back}");

            let cm_game = cm_per_360(800.0, game_sens, game);
            let cm_internal = cm_per_360_from_internal(800.0, internal);
            assert!((cm_game - cm_internal).abs() < 0.01, "{game:?}: {cm_game} vs {cm_internal}");
        }
    }
}
