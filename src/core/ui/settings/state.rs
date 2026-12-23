//! Ephemeral UI state for the redesigned Panorama-style Settings screen.

use bevy_egui::egui;

use crate::core::config::{AppearanceCfg, Settings};

/// Primary top-level category tabs matching the CS:GO Panorama layout rhythm.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsTab {
    #[default]
    Video,
    Audio,
    Game,
    MouseAim,
    Crosshair,
    AdsSight,
    Targets,
    Gun,
    FlickAssist,
}

impl SettingsTab {
    pub const ALL: [Self; 9] = [
        Self::Video,
        Self::Audio,
        Self::Game,
        Self::MouseAim,
        Self::Crosshair,
        Self::AdsSight,
        Self::Targets,
        Self::Gun,
        Self::FlickAssist,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Game => "Game",
            Self::MouseAim => "Mouse / Aim",
            Self::Crosshair => "Crosshair",
            Self::AdsSight => "ADS Sight",
            Self::Targets => "Targets",
            Self::Gun => "Gun",
            Self::FlickAssist => "Flick Assist",
        }
    }

    pub const fn order(self) -> i32 {
        match self {
            Self::Video => 0,
            Self::Audio => 1,
            Self::Game => 2,
            Self::MouseAim => 3,
            Self::Crosshair => 4,
            Self::AdsSight => 5,
            Self::Targets => 6,
            Self::Gun => 7,
            Self::FlickAssist => 8,
        }
    }

    pub const fn sections(self) -> &'static [SettingsSection] {
        match self {
            Self::Video => &[SettingsSection::VideoDisplay, SettingsSection::VideoAdvanced],
            Self::Audio => &[SettingsSection::AudioSound],
            Self::Game => &[
                SettingsSection::GameCombat,
                SettingsSection::GameEnvironment,
                SettingsSection::GameUi,
            ],
            Self::MouseAim => &[SettingsSection::AimSensitivity],
            Self::Crosshair => &[
                SettingsSection::CrosshairPreview,
                SettingsSection::CrosshairGeometry,
                SettingsSection::CrosshairStyle,
            ],
            Self::AdsSight => &[
                SettingsSection::AdsSightPreview,
                SettingsSection::AdsSightGallery,
                SettingsSection::AdsSightTuning,
            ],
            Self::Targets => &[
                SettingsSection::TargetsPreview,
                SettingsSection::TargetsAppearance,
                SettingsSection::TargetsStroke,
                SettingsSection::TargetsGlow,
            ],
            Self::Gun => &[
                SettingsSection::GunPreview,
                SettingsSection::GunViewmodel,
                SettingsSection::GunAppearance,
            ],
            Self::FlickAssist => &[
                SettingsSection::FlickAssistPreview,
                SettingsSection::FlickAssistPresets,
                SettingsSection::FlickAssistVisuals,
                SettingsSection::FlickAssistTuning,
            ],
        }
    }
}

/// Section headings used inside each settings tab and search grouping.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SettingsSection {
    VideoDisplay,
    VideoAdvanced,
    AudioSound,
    GameCombat,
    GameEnvironment,
    GameUi,
    AimSensitivity,
    CrosshairPreview,
    CrosshairGeometry,
    CrosshairStyle,
    AdsSightPreview,
    AdsSightGallery,
    AdsSightTuning,
    TargetsPreview,
    TargetsAppearance,
    TargetsStroke,
    TargetsGlow,
    GunPreview,
    GunViewmodel,
    GunAppearance,
    FlickAssistPreview,
    FlickAssistPresets,
    FlickAssistVisuals,
    FlickAssistTuning,
}

impl SettingsSection {
    pub const fn label(self) -> &'static str {
        match self {
            Self::VideoDisplay => "Video",
            Self::VideoAdvanced => "Advanced Video",
            Self::AudioSound => "Audio",
            Self::GameCombat => "Gameplay",
            Self::GameEnvironment => "Arena Environment",
            Self::GameUi => "Interface",
            Self::AimSensitivity => "Mouse & Camera",
            Self::CrosshairPreview => "Live Preview",
            Self::CrosshairGeometry => "Geometry",
            Self::CrosshairStyle => "Style & Color",
            Self::AdsSightPreview => "Live Optic Display",
            Self::AdsSightGallery => "Valorant ADS Sights",
            Self::AdsSightTuning => "Scale, Opacity, Shadow & Tint",
            Self::TargetsPreview => "Target Preview",
            Self::TargetsAppearance => "Color, Texture & Opacity",
            Self::TargetsStroke => "Stroke & Outline",
            Self::TargetsGlow => "Outer Glow",
            Self::GunPreview => "Viewmodel Preview",
            Self::GunViewmodel => "Viewmodel Position",
            Self::GunAppearance => "Opacity & Color",
            Self::FlickAssistPreview => "Live Flick Preview",
            Self::FlickAssistPresets => "Flick Assist & Presets",
            Self::FlickAssistVisuals => "Visual Coaching Cues (10)",
            Self::FlickAssistTuning => "Thresholds & Zones",
        }
    }
}

/// Backdrop tone for testing crosshair visibility in the live preview viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CrosshairBackdrop {
    #[default]
    Dark,
    Slate,
    Bright,
}

impl CrosshairBackdrop {
    pub const ALL: [Self; 3] = [Self::Dark, Self::Slate, Self::Bright];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::Slate => "Mid",
            Self::Bright => "Light",
        }
    }
}

/// Persistent local UI state while editing settings on the Settings screen.
pub struct SettingsUiState {
    pub initialized: bool,
    pub baseline: Settings,
    pub draft: Settings,
    pub active_tab: SettingsTab,
    pub search_query: String,
    pub open_dropdown: Option<egui::Id>,
    pub dropdown_opened_this_frame: bool,
    pub crosshair_backdrop: CrosshairBackdrop,
    pub ads_backdrop: CrosshairBackdrop,
}

impl Default for SettingsUiState {
    fn default() -> Self {
        Self {
            initialized: false,
            baseline: Settings::default(),
            draft: Settings::default(),
            active_tab: SettingsTab::Video,
            search_query: String::new(),
            open_dropdown: None,
            dropdown_opened_this_frame: false,
            crosshair_backdrop: CrosshairBackdrop::Dark,
            ads_backdrop: CrosshairBackdrop::Dark,
        }
    }
}

impl SettingsUiState {
    /// Syncs the working draft when entering the screen or after an external
    /// settings mutation (such as switching themes on the Appearance screen).
    pub fn sync_external(&mut self, committed: &Settings) {
        if !self.initialized || *committed != self.baseline {
            self.initialized = true;
            self.baseline = *committed;
            self.draft = *committed;
            self.open_dropdown = None;
        }
    }

    pub fn select_tab(&mut self, tab: SettingsTab) {
        self.active_tab = tab;
        self.open_dropdown = None;
        if !self.search_query.is_empty() {
            self.search_query.clear();
        }
    }

    pub fn is_dirty(&self, committed: &Settings) -> bool {
        self.draft != *committed
    }

    /// Resets every game setting controlled by the Settings screen to defaults,
    /// preserving the user's Appearance mode/surface theme while resetting UI accent.
    pub fn reset_draft_to_defaults(&mut self) {
        let mut appearance = self.draft.appearance;
        appearance.accent = AppearanceCfg::default().accent;
        self.draft = Settings {
            appearance,
            ..Settings::default()
        };
        self.open_dropdown = None;
    }

    pub fn discard(&mut self, committed: &Settings) {
        self.draft = *committed;
        self.baseline = *committed;
        self.open_dropdown = None;
    }

    pub fn apply(&mut self, committed: &mut Settings) {
        *committed = self.draft;
        self.baseline = self.draft;
        self.open_dropdown = None;
    }
}

/// Counts how many individual settings differ between `draft` and `committed`.
pub fn count_changed_settings(draft: &Settings, committed: &Settings) -> usize {
    [
        (draft.sens - committed.sens).abs() > 1e-4,
        draft.sens_game != committed.sens_game,
        (draft.mouse_dpi - committed.mouse_dpi).abs() > 0.5,
        (draft.fov_h - committed.fov_h).abs() > 1e-3,
        draft.video.window_mode != committed.video.window_mode,
        draft.video.vsync != committed.video.vsync,
        draft.video.fps_cap != committed.video.fps_cap,
        draft.video.msaa != committed.video.msaa,
        draft.audio.enabled != committed.audio.enabled,
        draft.audio.volume != committed.audio.volume,
        draft.show_gun != committed.show_gun,
        draft.hold_to_ads != committed.hold_to_ads,
        draft.recoil_enabled != committed.recoil_enabled,
        draft.camera_shake_enabled != committed.camera_shake_enabled,
        draft.crosshair.style != committed.crosshair.style,
        (draft.crosshair.size - committed.crosshair.size).abs() > 1e-3,
        (draft.crosshair.thickness - committed.crosshair.thickness).abs() > 1e-3,
        (draft.crosshair.gap - committed.crosshair.gap).abs() > 1e-3,
        draft.crosshair.color != committed.crosshair.color,
        draft.crosshair.outline != committed.crosshair.outline,
        draft.colors.floor != committed.colors.floor,
        draft.colors.ceiling != committed.colors.ceiling,
        draft.colors.walls != committed.colors.walls,
        draft.colors.target != committed.colors.target,
        draft.target.texture != committed.target.texture,
        (draft.target.opacity - committed.target.opacity).abs() > 1e-3,
        draft.target.stroke != committed.target.stroke,
        draft.target.stroke_color != committed.target.stroke_color,
        draft.target.outer_glow != committed.target.outer_glow,
        draft.target.glow_color != committed.target.glow_color,
        draft.appearance.accent != committed.appearance.accent,
        draft.auto_update_check != committed.auto_update_check,
        draft.gun.hand != committed.gun.hand,
        (draft.gun.offset_x - committed.gun.offset_x).abs() > 1e-4,
        (draft.gun.offset_y - committed.gun.offset_y).abs() > 1e-4,
        (draft.gun.opacity - committed.gun.opacity).abs() > 1e-3,
        draft.gun.use_custom_color != committed.gun.use_custom_color
            || (draft.gun.use_custom_color && draft.gun.color != committed.gun.color),
        draft.ads_sight.style != committed.ads_sight.style,
        (draft.ads_sight.scale - committed.ads_sight.scale).abs() > 1e-3,
        (draft.ads_sight.opacity - committed.ads_sight.opacity).abs() > 1e-3,
        draft.ads_sight.drop_shadow != committed.ads_sight.drop_shadow,
        draft.ads_sight.drop_shadow
            && (draft.ads_sight.drop_shadow_opacity - committed.ads_sight.drop_shadow_opacity)
                .abs()
                > 1e-3,
        draft.ads_sight.use_custom_color != committed.ads_sight.use_custom_color,
        draft.ads_sight.use_custom_color && draft.ads_sight.color != committed.ads_sight.color,
        draft.flick_assist != committed.flick_assist,
    ]
    .into_iter()
    .filter(|&changed| changed)
    .count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::config::{ThemeMode, WindowMode};

    #[test]
    fn staged_draft_apply_discard_and_reset() {
        let mut committed = Settings::default();
        committed.appearance.mode = ThemeMode::Light;

        let mut ui = SettingsUiState::default();
        ui.sync_external(&committed);
        assert!(!ui.is_dirty(&committed));
        assert_eq!(count_changed_settings(&ui.draft, &committed), 0);

        ui.draft.sens = 2.5;
        ui.draft.video.window_mode = WindowMode::Fullscreen;
        assert!(ui.is_dirty(&committed));
        assert_eq!(count_changed_settings(&ui.draft, &committed), 2);

        // Discard restores committed snapshot
        ui.discard(&committed);
        assert!(!ui.is_dirty(&committed));
        assert_eq!(ui.draft.sens, committed.sens);

        // Apply commits draft
        ui.draft.fov_h = 115.0;
        ui.apply(&mut committed);
        assert!(!ui.is_dirty(&committed));
        assert!((committed.fov_h - 115.0).abs() < 1e-4);

        // Reset defaults resets game settings while keeping Light Mode theme intact
        ui.reset_draft_to_defaults();
        assert!((ui.draft.fov_h - Settings::default().fov_h).abs() < 1e-4);
        assert_eq!(ui.draft.appearance.mode, ThemeMode::Light);
    }
}
