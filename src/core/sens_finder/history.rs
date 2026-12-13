//! TOML persistence for Adaptive Sensitivity Finder assessments & setup defaults.
//!
//! Stored separately from `scores.toml` in `sens_finder.toml` using AimRust's atomic
//! `.toml.tmp` + rename write and `.toml.bak` corruption fallback.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::config::write_file_atomic;
use crate::core::paths;
use crate::core::sens_finder::game_profiles::GameId;

const HISTORY_FILE: &str = "sens_finder.toml";
const MAX_HISTORY_RECORDS: usize = 50;

/// Assessment duration preset chosen in Stage 1.
#[allow(clippy::enum_variant_names)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TestDurationMode {
    #[default]
    Quick3Min,
    Extended5Min,
    Deep10Min,
}

impl TestDurationMode {
    pub const ALL: [TestDurationMode; 3] = [
        TestDurationMode::Quick3Min,
        TestDurationMode::Extended5Min,
        TestDurationMode::Deep10Min,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Quick3Min => "3 Min · Quick",
            Self::Extended5Min => "5 Min · Extended",
            Self::Deep10Min => "10 Min · Deep",
        }
    }

    pub const fn short_label(self) -> &'static str {
        match self {
            Self::Quick3Min => "3 Min",
            Self::Extended5Min => "5 Min",
            Self::Deep10Min => "10 Min",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Quick3Min => "5 coarse candidates + top-2 fine validation (~3 min).",
            Self::Extended5Min => "5 coarse + fine-tuning + repeated validation (~5 min).",
            Self::Deep10Min => "7-point sweep + 3-point fine search + multi-repeat validation (~10 min).",
        }
    }
}

/// Persisted last-used Stage 1 setup values.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedSetup {
    pub dpi: f32,
    pub game: GameId,
    pub baseline_game_sens: f32,
    pub duration_mode: TestDurationMode,
    pub calibrated_dpi: Option<f32>,
}

impl Default for SavedSetup {
    fn default() -> Self {
        Self {
            dpi: 800.0,
            game: GameId::Valorant,
            baseline_game_sens: 0.35,
            duration_mode: TestDurationMode::Quick3Min,
            calibrated_dpi: None,
        }
    }
}

/// Compact summary of one candidate saved alongside an assessment record.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SavedCandidateSummary {
    pub cm_per_360: f32,
    pub total_score: f32,
    pub flick_score: f32,
    pub tracking_score: f32,
    pub micro_score: f32,
}

/// Single completed Adaptive Sensitivity Finder assessment.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SensAssessmentRecord {
    pub unix_secs: u64,
    pub game: GameId,
    pub dpi: f32,
    pub duration_mode: TestDurationMode,
    pub baseline_cm360: f32,
    pub recommended_cm360: f32,
    pub recommended_game_sens: f32,
    pub confidence_label: String,
    pub confidence_pct: f32,
    pub total_score: f32,
    pub baseline_total_score: f32,
    pub flick_score: f32,
    pub tracking_score: f32,
    pub micro_score: f32,
    pub insights: Vec<String>,
    pub candidates: Vec<SavedCandidateSummary>,
}

/// Persistent Adaptive Sensitivity Finder data loaded from `sens_finder.toml`.
#[derive(Resource, Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SensFinderHistory {
    pub setup: SavedSetup,
    pub records: Vec<SensAssessmentRecord>,
}

impl SensFinderHistory {
    pub fn push_record(&mut self, record: SensAssessmentRecord) {
        self.records.push(record);
        if self.records.len() > MAX_HISTORY_RECORDS {
            let drain = self.records.len() - MAX_HISTORY_RECORDS;
            self.records.drain(0..drain);
        }
    }
}

pub fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn history_path() -> Option<PathBuf> {
    paths::config_file_path(HISTORY_FILE)
}

fn backup_path(path: &Path) -> PathBuf {
    path.with_extension("toml.bak")
}

pub fn load_history_from_disk() -> SensFinderHistory {
    let Some(path) = history_path() else {
        return SensFinderHistory::default();
    };
    load_history_from_path(&path)
}

pub fn load_history_from_path(path: &Path) -> SensFinderHistory {
    match std::fs::read_to_string(path) {
        Ok(text) => match toml::from_str::<SensFinderHistory>(&text) {
            Ok(data) => data,
            Err(_) => {
                let _ = std::fs::rename(path, backup_path(path));
                SensFinderHistory::default()
            }
        },
        Err(_) => SensFinderHistory::default(),
    }
}

pub fn save_history(history: &SensFinderHistory) {
    let Some(path) = history_path() else {
        return;
    };
    if let Ok(text) = toml::to_string_pretty(history) {
        write_file_atomic(&path, &text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_roundtrip_and_defaults() {
        let mut h = SensFinderHistory::default();
        h.setup.dpi = 1600.0;
        h.setup.duration_mode = TestDurationMode::Deep10Min;
        h.push_record(SensAssessmentRecord {
            unix_secs: 1_700_000_000,
            game: GameId::Cs2,
            dpi: 1600.0,
            duration_mode: TestDurationMode::Deep10Min,
            baseline_cm360: 40.0,
            recommended_cm360: 36.5,
            recommended_game_sens: 0.71,
            confidence_label: "High".into(),
            confidence_pct: 84.0,
            total_score: 79.5,
            baseline_total_score: 71.2,
            flick_score: 81.0,
            tracking_score: 77.0,
            micro_score: 80.5,
            insights: vec!["Balanced speed and stopping accuracy.".into()],
            candidates: vec![SavedCandidateSummary {
                cm_per_360: 36.5,
                total_score: 79.5,
                flick_score: 81.0,
                tracking_score: 77.0,
                micro_score: 80.5,
            }],
        });

        let toml_str = toml::to_string_pretty(&h).expect("serialize");
        let parsed: SensFinderHistory = toml::from_str(&toml_str).expect("deserialize");
        assert_eq!(parsed.records.len(), 1);
        assert_eq!(parsed.setup.duration_mode, TestDurationMode::Deep10Min);
        assert!((parsed.records[0].recommended_cm360 - 36.5).abs() < 0.001);

        // Missing fields should cleanly default via #[serde(default)].
        let minimal: SensFinderHistory = toml::from_str("").expect("empty default");
        assert_eq!(minimal.setup.dpi, 800.0);
        assert!(minimal.records.is_empty());
    }
}
