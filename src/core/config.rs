use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub use crate::core::ads_sight::{AdsSightCfg, AdsSightStyle};
pub use crate::core::flick::FlickAssistCfg;
pub use crate::core::sens_finder::game_profiles::GameId;
use crate::core::paths;

const CONFIG_FILE: &str = "settings.toml";
const SAVE_DEBOUNCE_SECS: f32 = 0.5;

#[derive(Resource, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sens: f32,
    pub sens_game: GameId,
    pub mouse_dpi: f32,
    pub fov_h: f32,
    pub crosshair: CrosshairCfg,
    pub colors: ColorsCfg,
    pub appearance: AppearanceCfg,
    pub video: VideoCfg,
    pub audio: AudioCfg,
    pub target: TargetCfg,
    pub gun: GunCfg,
    pub ads_sight: AdsSightCfg,
    pub flick_assist: FlickAssistCfg,
    pub show_gun: bool,
    pub hold_to_ads: bool,
    pub recoil_enabled: bool,
    pub camera_shake_enabled: bool,
    pub doa_mode_enabled: bool,
    pub map_time_of_day: MapTimeOfDay,
    pub auto_update_check: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sens: 1.0,
            sens_game: GameId::Cs2,
            mouse_dpi: 800.0,
            fov_h: 103.0,
            crosshair: CrosshairCfg::default(),
            colors: ColorsCfg::default(),
            appearance: AppearanceCfg::default(),
            video: VideoCfg::default(),
            audio: AudioCfg::default(),
            target: TargetCfg::default(),
            gun: GunCfg::default(),
            ads_sight: AdsSightCfg::default(),
            flick_assist: FlickAssistCfg::default(),
            show_gun: true,
            hold_to_ads: true,
            recoil_enabled: true,
            camera_shake_enabled: true,
            doa_mode_enabled: false,
            map_time_of_day: MapTimeOfDay::Day,
            auto_update_check: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CrosshairCfg {
    pub style: CrosshairStyle,
    pub size: f32,
    pub thickness: f32,
    pub gap: f32,
    pub color: [u8; 3],
    pub outline: bool,
}

impl Default for CrosshairCfg {
    fn default() -> Self {
        Self {
            style: CrosshairStyle::Dot,
            size: 10.0,
            thickness: 2.0,
            gap: 4.0,
            color: [0, 255, 102],
            outline: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrosshairStyle {
    #[default]
    Dot,
    Cross,
    Circle,
    T,
}

impl CrosshairStyle {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dot => "Dot",
            Self::Cross => "Cross",
            Self::Circle => "Circle",
            Self::T => "T",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorsCfg {
    pub floor: [u8; 3],
    pub ceiling: [u8; 3],
    pub walls: [u8; 3],
    pub target: [u8; 3],
    pub background_accent: [u8; 3],
}

impl Default for ColorsCfg {
    fn default() -> Self {
        Self {
            floor: [43, 45, 49],
            ceiling: [28, 29, 33],
            walls: [58, 61, 68],
            target: [255, 90, 54],
            background_accent: [79, 140, 255],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CornerStyle {
    Sharp,
    Balanced,
    #[default]
    Soft,
    Pill,
}

impl CornerStyle {
    pub const ALL: [Self; 4] = [Self::Sharp, Self::Balanced, Self::Soft, Self::Pill];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sharp => "Sharp",
            Self::Balanced => "Balanced",
            Self::Soft => "Soft",
            Self::Pill => "Rounded",
        }
    }

    /// `(panel, lg, md, sm)` corner radii in logical pixels.
    pub const fn radii(self) -> (u8, u8, u8, u8) {
        match self {
            Self::Sharp => (8, 7, 5, 4),
            Self::Balanced => (14, 12, 9, 6),
            Self::Soft => (18, 16, 12, 8),
            Self::Pill => (24, 20, 14, 10),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackgroundStyle {
    #[default]
    Static,
    Animated,
}

impl BackgroundStyle {
    #[allow(dead_code)]
    pub const ALL: [Self; 2] = [Self::Static, Self::Animated];

    #[allow(dead_code)]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Static => "Static Gradient",
            Self::Animated => "Animated Blur",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceCfg {
    pub mode: ThemeMode,
    pub accent: [u8; 3],
    pub highlight: [u8; 3],
    pub custom_surfaces: bool,
    pub canvas_color: [u8; 3],
    pub surface_color: [u8; 3],
    pub corner_style: CornerStyle,
    /// Atmospheric top canvas glow & hero wash strength (`0.0..=1.0`).
    pub ambient_glow: f32,
    /// Delicate 1px top specular highlight rim on glass panels.
    pub specular_rim: bool,
    /// Enables 1px outline strokes around cards, tiles, and controls.
    pub border_enabled: bool,
    /// Custom RGB stroke color for cards and items when `border_enabled` is true.
    pub border_color: [u8; 3],
    /// Stronger card and control hairline borders for extra definition.
    pub high_contrast_borders: bool,
    /// Canvas background mode: static top ambient gradient or animated blurred light clouds.
    pub background_style: BackgroundStyle,
    /// Primary RGB tint driving the animated blurry background (base stays Dark/Light from theme).
    pub animated_bg_color: [u8; 3],
}

impl AppearanceCfg {
    pub const fn default_border_for_mode(mode: ThemeMode) -> [u8; 3] {
        match mode {
            ThemeMode::Dark => [36, 43, 56],
            ThemeMode::Light => [210, 220, 232],
        }
    }
}

impl Default for AppearanceCfg {
    fn default() -> Self {
        Self {
            mode: ThemeMode::Dark,
            accent: [165, 220, 235],      // Heronite Glacial Ice (#A5DCEB)
            highlight: [245, 205, 91],    // Heronite Refined Gold (#F5CD5B)
            custom_surfaces: false,
            canvas_color: [7, 9, 12],     // Deep Nord Night (#07090C)
            surface_color: [20, 25, 34],  // Nord Glass Panel (#141922)
            corner_style: CornerStyle::Soft,
            ambient_glow: 1.0,
            specular_rim: true,
            border_enabled: true,
            border_color: Self::default_border_for_mode(ThemeMode::Dark),
            high_contrast_borders: false,
            background_style: BackgroundStyle::Static,
            animated_bg_color: [14, 132, 245], // Vibrant cobalt-azure cloud tint
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoCfg {
    pub vsync: bool,
    pub fps_cap: u32,
    pub window_mode: WindowMode,
    pub msaa: MsaaMode,
}

impl Default for VideoCfg {
    fn default() -> Self {
        Self {
            vsync: true,
            fps_cap: 0,
            window_mode: WindowMode::Windowed,
            msaa: MsaaMode::Sample4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MsaaMode {
    Off,
    Sample2,
    #[default]
    Sample4,
}

impl MsaaMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Sample2 => "2x",
            Self::Sample4 => "4x",
        }
    }

    pub const fn to_bevy_msaa(self) -> Msaa {
        match self {
            Self::Off => Msaa::Off,
            Self::Sample2 => Msaa::Sample2,
            Self::Sample4 => Msaa::Sample4,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowMode {
    #[default]
    Windowed,
    Borderless,
    Fullscreen,
}

impl WindowMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Windowed => "Windowed",
            Self::Borderless => "Borderless",
            Self::Fullscreen => "Fullscreen",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioCfg {
    pub enabled: bool,
    /// Master SFX volume percentage (`0..=100`).
    pub volume: u32,
}

impl Default for AudioCfg {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 80,
        }
    }
}

/// Lighting atmosphere for the Default Open-Horizon map (`Day` or `Night`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MapTimeOfDay {
    #[default]
    Day,
    Night,
}

impl MapTimeOfDay {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Night => "Night",
        }
    }

    pub const fn is_night(self) -> bool {
        matches!(self, Self::Night)
    }
}

/// Surface finish applied uniformly to all targets across every task.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetTexture {
    #[default]
    Matte,
    Glassy,
}

impl TargetTexture {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Matte => "Matte",
            Self::Glassy => "Glassy",
        }
    }
}

/// Visual configuration applied uniformly to every target in every task.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TargetCfg {
    /// Surface texture finish (`Matte` or `Glassy`).
    pub texture: TargetTexture,
    /// Target opacity (`0.10..=1.00`).
    pub opacity: f32,
    /// Optional crisp outline stroke around every target.
    pub stroke: bool,
    /// Custom RGB color for the target outline stroke.
    pub stroke_color: [u8; 3],
    /// Optional luminous outer glow halo around every target.
    pub outer_glow: bool,
    /// Custom RGB color for the outer glow halo.
    pub glow_color: [u8; 3],
}

impl Default for TargetCfg {
    fn default() -> Self {
        Self {
            texture: TargetTexture::Matte,
            opacity: 1.0,
            stroke: true,
            stroke_color: [18, 20, 26],
            outer_glow: false,
            glow_color: [255, 165, 70],
        }
    }
}

/// Dominant viewmodel side for the first-person weapon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GunHand {
    #[default]
    Right,
    Left,
}

impl GunHand {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Right => "Right",
            Self::Left => "Left",
        }
    }

    pub const fn sign(self) -> f32 {
        match self {
            Self::Right => 1.0,
            Self::Left => -1.0,
        }
    }
}

/// First-person gun viewmodel customization (side, X/Y offset, opacity, and finish color).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GunCfg {
    pub hand: GunHand,
    /// Horizontal offset in meters (`-0.12..=0.12`).
    pub offset_x: f32,
    /// Vertical offset in meters (`-0.12..=0.12`).
    pub offset_y: f32,
    /// Material opacity (`0.10..=1.00`).
    pub opacity: f32,
    /// When `false`, preserves the original pistol texture/material (opacity still applies).
    pub use_custom_color: bool,
    /// RGB paint color applied when `use_custom_color` is `true`.
    pub color: [u8; 3],
}

impl Default for GunCfg {
    fn default() -> Self {
        Self {
            hand: GunHand::Right,
            offset_x: 0.0,
            offset_y: 0.0,
            opacity: 1.0,
            use_custom_color: false,
            color: [165, 220, 235],
        }
    }
}

fn settings_path() -> Option<PathBuf> {
    paths::config_file_path(CONFIG_FILE)
}

/// Loads settings from disk (`settings.toml`), creating or backing up corrupt files as needed.
pub fn load_or_default() -> Settings {
    let Some(path) = settings_path() else {
        return Settings::default();
    };

    let (settings, should_write) = match std::fs::read_to_string(&path) {
        Ok(text) => match toml::from_str::<Settings>(&text) {
            Ok(settings) => (settings, false),
            Err(_) => {
                let _ = std::fs::rename(&path, backup_path(&path));
                (Settings::default(), true)
            }
        },
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => (Settings::default(), true),
        Err(_) => {
            let _ = std::fs::rename(&path, backup_path(&path));
            (Settings::default(), true)
        }
    };

    if should_write {
        write_settings(&path, &settings);
    }
    settings
}

fn backup_path(path: &Path) -> PathBuf {
    path.with_extension("toml.bak")
}

/// Writes atomically via a temporary sibling file and rename so crashes cannot truncate the config.
pub(crate) fn write_file_atomic(path: &Path, contents: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("toml.tmp");
    if std::fs::write(&tmp, contents).is_ok() {
        if std::fs::rename(&tmp, path).is_err() {
            let _ = std::fs::write(path, contents);
            let _ = std::fs::remove_file(&tmp);
        }
    } else {
        let _ = std::fs::write(path, contents);
    }
}

fn write_settings(path: &Path, settings: &Settings) {
    if let Ok(text) = toml::to_string_pretty(settings) {
        write_file_atomic(path, &text);
    }
}

/// Writes the current settings to `settings.toml`.
pub fn save_settings(settings: &Settings) {
    if let Some(path) = settings_path() {
        write_settings(&path, settings);
    }
}

/// Saves 0.5 s after the `Settings` resource last changed.
pub fn autosave_settings(settings: Res<Settings>, time: Res<Time>, mut pending: Local<Option<Timer>>) {
    if settings.is_changed() {
        *pending = Some(Timer::from_seconds(SAVE_DEBOUNCE_SECS, TimerMode::Once));
    }
    let Some(timer) = pending.as_mut() else { return; };
    timer.tick(time.delta());
    if timer.just_finished() {
        save_settings(&settings);
        *pending = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_toml_roundtrip_and_backward_compat() {
        let s = Settings { doa_mode_enabled: true, sens: 1.75, ..Settings::default() };
        let encoded = toml::to_string_pretty(&s).expect("serialize settings");
        let decoded: Settings = toml::from_str(&encoded).expect("deserialize settings");
        assert_eq!(decoded, s);

        // Older settings.toml missing newer fields must default cleanly
        let legacy: Settings = toml::from_str("sens = 2.0\nfov_h = 90.0\n").expect("legacy parse");
        assert!(!legacy.doa_mode_enabled);
        assert_eq!(legacy.sens, 2.0);
        assert_eq!((legacy.sens_game, legacy.mouse_dpi), (GameId::Cs2, 800.0));
        assert_eq!(legacy.video.msaa, MsaaMode::Sample4);
        assert_eq!(legacy.appearance, AppearanceCfg::default());
        assert_eq!(legacy.target, TargetCfg::default());
        assert_eq!(legacy.gun, GunCfg::default());
        assert_eq!(legacy.ads_sight, AdsSightCfg::default());
        assert_eq!(legacy.map_time_of_day, MapTimeOfDay::Day);
    }
}
