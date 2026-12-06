//! Categorized Panorama settings sections, unified search filtering,
//! and the panoramic live crosshair preview viewport.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Rect, RichText, Sense, Stroke,
    StrokeKind, pos2, vec2,
};

use crate::core::config::{CrosshairCfg, CrosshairStyle, MsaaMode, Settings, WindowMode};
use crate::core::ui::crosshair::draw_crosshair;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme};

use super::gun;
use super::panorama::{
    panorama_color_row, panorama_dropdown_row, panorama_slider_f32_row, panorama_slider_u32_row,
    panorama_toggle_row, section_heading,
};
use super::state::{CrosshairBackdrop, SettingsSection, SettingsTab, SettingsUiState};
use super::targets;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingItem {
    // Video — Display
    WindowMode,
    VSync,
    FpsCap,
    // Video — Advanced
    Msaa,
    // Audio
    AudioEnabled,
    AudioVolume,
    // Game — Gameplay
    HoldToAds,
    Recoil,
    CameraShake,
    // Game — Environment
    FloorColor,
    CeilingColor,
    WallsColor,
    // Game — Interface
    UiAccent,
    // Mouse / Aim
    Sensitivity,
    FovH,
    // Crosshair — Geometry
    CrosshairSize,
    CrosshairThickness,
    CrosshairGap,
    // Crosshair — Style & Color
    CrosshairStyle,
    CrosshairColor,
    CrosshairOutline,
    // Targets — Surface & Opacity
    TargetColorPresets,
    TargetColor,
    TargetTexture,
    TargetOpacity,
    // Targets — Stroke & Outline
    TargetStroke,
    TargetStrokeColor,
    // Targets — Outer Glow
    TargetOuterGlow,
    TargetGlowColor,
    // Gun — Viewmodel
    ShowGun,
    GunHand,
    GunOffsetX,
    GunOffsetY,
    // Gun — Appearance
    GunOpacity,
    GunColorPresets,
    GunCustomColor,
}

impl SettingItem {
    pub const ALL: [Self; 36] = [
        Self::WindowMode,
        Self::VSync,
        Self::FpsCap,
        Self::Msaa,
        Self::AudioEnabled,
        Self::AudioVolume,
        Self::HoldToAds,
        Self::Recoil,
        Self::CameraShake,
        Self::FloorColor,
        Self::CeilingColor,
        Self::WallsColor,
        Self::UiAccent,
        Self::Sensitivity,
        Self::FovH,
        Self::CrosshairSize,
        Self::CrosshairThickness,
        Self::CrosshairGap,
        Self::CrosshairStyle,
        Self::CrosshairColor,
        Self::CrosshairOutline,
        Self::TargetColorPresets,
        Self::TargetColor,
        Self::TargetTexture,
        Self::TargetOpacity,
        Self::TargetStroke,
        Self::TargetStrokeColor,
        Self::TargetOuterGlow,
        Self::TargetGlowColor,
        Self::ShowGun,
        Self::GunHand,
        Self::GunOffsetX,
        Self::GunOffsetY,
        Self::GunOpacity,
        Self::GunColorPresets,
        Self::GunCustomColor,
    ];

    pub const fn section(self) -> SettingsSection {
        match self {
            Self::WindowMode | Self::VSync | Self::FpsCap => SettingsSection::VideoDisplay,
            Self::Msaa => SettingsSection::VideoAdvanced,
            Self::AudioEnabled | Self::AudioVolume => SettingsSection::AudioSound,
            Self::HoldToAds | Self::Recoil | Self::CameraShake => SettingsSection::GameCombat,
            Self::FloorColor | Self::CeilingColor | Self::WallsColor => {
                SettingsSection::GameEnvironment
            }
            Self::UiAccent => SettingsSection::GameUi,
            Self::Sensitivity | Self::FovH => SettingsSection::AimSensitivity,
            Self::CrosshairSize | Self::CrosshairThickness | Self::CrosshairGap => {
                SettingsSection::CrosshairGeometry
            }
            Self::CrosshairStyle | Self::CrosshairColor | Self::CrosshairOutline => {
                SettingsSection::CrosshairStyle
            }
            Self::TargetColorPresets
            | Self::TargetColor
            | Self::TargetTexture
            | Self::TargetOpacity => SettingsSection::TargetsAppearance,
            Self::TargetStroke | Self::TargetStrokeColor => SettingsSection::TargetsStroke,
            Self::TargetOuterGlow | Self::TargetGlowColor => SettingsSection::TargetsGlow,
            Self::ShowGun | Self::GunHand | Self::GunOffsetX | Self::GunOffsetY => {
                SettingsSection::GunViewmodel
            }
            Self::GunOpacity | Self::GunColorPresets | Self::GunCustomColor => {
                SettingsSection::GunAppearance
            }
        }
    }

    const fn keywords(self) -> &'static str {
        match self {
            Self::WindowMode => "window display mode fullscreen borderless windowed video",
            Self::VSync => "vsync vertical sync tear video display",
            Self::FpsCap => "fps cap frame rate limit max framerate unlimited video",
            Self::Msaa => "msaa anti aliasing multisample graphics advanced video quality",
            Self::AudioEnabled => "hit miss sound effects audio sfx mute enable",
            Self::AudioVolume => "volume master audio sound sfx loudness",
            Self::HoldToAds => "hold ads aim down sights toggle scope right click gameplay",
            Self::Recoil => "recoil kick weapon spray gameplay",
            Self::CameraShake => "camera shake screen motion gameplay",
            Self::FloorColor => "floor color arena environment map ground",
            Self::CeilingColor => "ceiling color arena environment sky roof",
            Self::WallsColor => "walls color arena environment room",
            Self::TargetColorPresets => "target color presets swatch hue sphere orb enemy aim",
            Self::TargetColor => "target color sphere orb enemy aim custom rgb",
            Self::TargetTexture => "target texture surface material glassy glossy matte mate finish",
            Self::TargetOpacity => "target opacity oppacity alpha transparency transparent percent",
            Self::TargetStroke => "target stroke outline border edge ring enable toggle",
            Self::TargetStrokeColor => "target stroke color outline border edge rgb",
            Self::TargetOuterGlow => "target outer glow halo outline rim aura neon enable toggle",
            Self::TargetGlowColor => "target glow color halo aura outline rgb",
            Self::UiAccent => "ui accent color theme highlight interface",
            Self::Sensitivity => "mouse sensitivity sens aim dpi speed",
            Self::FovH => "fov horizontal field of view camera aim",
            Self::CrosshairSize => "crosshair size length scale reticle",
            Self::CrosshairThickness => "crosshair thickness width stroke reticle",
            Self::CrosshairGap => "crosshair gap center space spread reticle",
            Self::CrosshairStyle => "crosshair style dot cross circle t shape reticle",
            Self::CrosshairColor => "crosshair color tint reticle",
            Self::CrosshairOutline => "crosshair outline border shadow contrast reticle",
            Self::ShowGun => "show gun weapon viewmodel hide pistol gameplay",
            Self::GunHand => "gun hand side left right viewmodel pistol weapon mirror",
            Self::GunOffsetX => "gun position x horizontal offset viewmodel pistol weapon",
            Self::GunOffsetY => "gun position y vertical height offset viewmodel pistol weapon",
            Self::GunOpacity => "gun opacity alpha transparency transparent fade viewmodel weapon",
            Self::GunColorPresets => "gun color preset skin finish paint pistol weapon",
            Self::GunCustomColor => "gun custom color rgb skin paint pistol weapon",
        }
    }

    pub fn matches_query(self, query_lower: &str) -> bool {
        let hay = self.keywords();
        query_lower
            .split_whitespace()
            .all(|token| hay.contains(token))
    }
}

/// Renders either the active category tab or cross-category search results.
pub fn render_settings_body(
    ui: &mut egui::Ui,
    state: &mut SettingsUiState,
    committed: &Settings,
) {
    let query = state.search_query.trim().to_ascii_lowercase();
    if !query.is_empty() {
        render_search_results(ui, state, committed, &query);
        return;
    }

    let tab = state.active_tab;
    let sections = tab.sections();
    for (idx, &sec) in sections.iter().enumerate() {
        if sec == SettingsSection::TargetsPreview {
            ui.add_space(6.0);
            targets::render_target_preview_stage(
                ui,
                state.draft.colors.target,
                &state.draft.target,
            );
            continue;
        }
        if sec == SettingsSection::GunPreview {
            ui.add_space(6.0);
            gun::render_gun_preview_stage(ui, state.draft.show_gun, &mut state.draft.gun);
            continue;
        }
        section_heading(ui, sec.label(), idx == 0);
        if sec == SettingsSection::CrosshairPreview {
            render_crosshair_stage(ui, &state.draft.crosshair, &mut state.crosshair_backdrop);
        } else {
            for item in SettingItem::ALL {
                if item.section() == sec {
                    render_item(ui, item, state, committed);
                }
            }
        }
    }

    // Subtle helper footer note for Audio / Video when helpful
    if tab == SettingsTab::Video {
        ui.add_space(16.0);
        ui.label(
            RichText::new("Display changes take effect immediately once you click Apply Changes.")
                .font(fonts::regular(11.5))
                .color(theme::palette().text_subtle),
        );
    }
}

fn render_search_results(
    ui: &mut egui::Ui,
    state: &mut SettingsUiState,
    committed: &Settings,
    query_lower: &str,
) {
    let matches: Vec<SettingItem> = SettingItem::ALL
        .into_iter()
        .filter(|item| item.matches_query(query_lower))
        .collect();

    if matches.is_empty() {
        render_empty_search(ui, state);
        return;
    }

    let pal = theme::palette();
    let count = matches.len();
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let summary = if count == 1 {
            format!("1 setting matching \"{}\"", state.search_query.trim())
        } else {
            format!("{count} settings matching \"{}\"", state.search_query.trim())
        };
        ui.label(
            RichText::new(summary)
                .font(fonts::medium(12.0))
                .color(pal.text_subtle),
        );
        let clear = ui
            .add(
                egui::Label::new(
                    RichText::new("Clear")
                        .font(fonts::bold(11.5))
                        .color(pal.accent),
                )
                .sense(Sense::click()),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if clear.clicked() {
            state.search_query.clear();
        }
    });
    ui.add_space(6.0);

    let has_crosshair = matches.iter().any(|item| {
        matches!(
            item.section(),
            SettingsSection::CrosshairGeometry | SettingsSection::CrosshairStyle
        )
    });
    let has_targets = matches.iter().any(|item| {
        matches!(
            item.section(),
            SettingsSection::TargetsAppearance
                | SettingsSection::TargetsStroke
                | SettingsSection::TargetsGlow
        )
    });
    let has_gun = matches.iter().any(|item| {
        matches!(
            item.section(),
            SettingsSection::GunViewmodel | SettingsSection::GunAppearance
        )
    });
    if has_crosshair {
        ui.add_space(4.0);
        render_crosshair_stage(ui, &state.draft.crosshair, &mut state.crosshair_backdrop);
    }
    if has_targets {
        ui.add_space(4.0);
        targets::render_target_preview_stage(ui, state.draft.colors.target, &state.draft.target);
    }
    if has_gun {
        ui.add_space(4.0);
        gun::render_gun_preview_stage(ui, state.draft.show_gun, &mut state.draft.gun);
    }

    let mut last_section: Option<SettingsSection> = None;
    for (idx, item) in matches.into_iter().enumerate() {
        let sec = item.section();
        if last_section != Some(sec) {
            section_heading(
                ui,
                sec.label(),
                idx == 0 && !has_crosshair && !has_targets && !has_gun,
            );
            last_section = Some(sec);
        }
        render_item(ui, item, state, committed);
    }
}

fn render_empty_search(ui: &mut egui::Ui, state: &mut SettingsUiState) {
    let pal = theme::palette();
    ui.add_space(48.0);
    ui.vertical_centered(|ui| {
        icons::widget(ui, Icon::Search, 28.0, pal.text_subtle);
        ui.add_space(10.0);
        ui.label(
            RichText::new(format!("No settings matching \"{}\"", state.search_query.trim()))
                .font(fonts::bold(14.5))
                .color(pal.text),
        );
        ui.add_space(4.0);
        ui.label(
            RichText::new("Try searching for sensitivity, fov, vsync, msaa, crosshair, or audio.")
                .font(fonts::regular(12.0))
                .color(pal.text_subtle),
        );
        ui.add_space(14.0);
        if theme::pill_action(
            ui,
            Some(Icon::Close),
            "Clear Search",
            theme::ButtonTone::Secondary,
            32.0,
        )
        .clicked()
        {
            state.search_query.clear();
        }
    });
}

fn render_item(
    ui: &mut egui::Ui,
    item: SettingItem,
    state: &mut SettingsUiState,
    committed: &Settings,
) {
    match item {
        SettingItem::WindowMode => {
            let mut val = state.draft.video.window_mode;
            panorama_dropdown_row(
                ui,
                state,
                "window_mode",
                "Display Mode",
                None,
                &mut val,
                committed.video.window_mode,
                &[
                    (WindowMode::Windowed, WindowMode::Windowed.as_str()),
                    (WindowMode::Borderless, WindowMode::Borderless.as_str()),
                    (WindowMode::Fullscreen, WindowMode::Fullscreen.as_str()),
                ],
            );
            state.draft.video.window_mode = val;
        }
        SettingItem::VSync => {
            panorama_toggle_row(
                ui,
                "vsync",
                "Wait for Vertical Sync",
                Some("Reduces screen tearing"),
                &mut state.draft.video.vsync,
                committed.video.vsync,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::FpsCap => {
            panorama_slider_u32_row(
                ui,
                "fps_cap",
                "Max Frame Rate",
                Some("0 = Unlimited"),
                &mut state.draft.video.fps_cap,
                committed.video.fps_cap,
                0..=360,
                " FPS",
                Some("UNLIMITED"),
            );
        }
        SettingItem::Msaa => {
            let mut val = state.draft.video.msaa;
            panorama_dropdown_row(
                ui,
                state,
                "msaa",
                "Multisampling Anti-Aliasing Mode",
                None,
                &mut val,
                committed.video.msaa,
                &[
                    (MsaaMode::Off, "Disabled"),
                    (MsaaMode::Sample2, "2x MSAA"),
                    (MsaaMode::Sample4, "4x MSAA"),
                ],
            );
            state.draft.video.msaa = val;
        }
        SettingItem::AudioEnabled => {
            panorama_toggle_row(
                ui,
                "audio_enabled",
                "Hit & Miss Sound Effects",
                Some("Acoustic feedback on shots"),
                &mut state.draft.audio.enabled,
                committed.audio.enabled,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::AudioVolume => {
            ui.add_enabled_ui(state.draft.audio.enabled, |ui| {
                panorama_slider_u32_row(
                    ui,
                    "audio_volume",
                    "Master SFX Volume",
                    None,
                    &mut state.draft.audio.volume,
                    committed.audio.volume,
                    0..=100,
                    "%",
                    None,
                );
            });
        }
        SettingItem::ShowGun => {
            panorama_toggle_row(
                ui,
                "show_gun",
                "Show Weapon Viewmodel",
                None,
                &mut state.draft.show_gun,
                committed.show_gun,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::HoldToAds => {
            panorama_toggle_row(
                ui,
                "hold_to_ads",
                "Aim Down Sights Mode",
                Some("Right-click behavior"),
                &mut state.draft.hold_to_ads,
                committed.hold_to_ads,
                "HOLD",
                "TOGGLE",
            );
        }
        SettingItem::Recoil => {
            panorama_toggle_row(
                ui,
                "recoil",
                "Weapon Recoil",
                None,
                &mut state.draft.recoil_enabled,
                committed.recoil_enabled,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::CameraShake => {
            panorama_toggle_row(
                ui,
                "camera_shake",
                "Camera Shake",
                None,
                &mut state.draft.camera_shake_enabled,
                committed.camera_shake_enabled,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::FloorColor => {
            panorama_color_row(
                ui,
                "floor_color",
                "Arena Floor Color",
                None,
                &mut state.draft.colors.floor,
                committed.colors.floor,
            );
        }
        SettingItem::CeilingColor => {
            panorama_color_row(
                ui,
                "ceiling_color",
                "Arena Ceiling Color",
                None,
                &mut state.draft.colors.ceiling,
                committed.colors.ceiling,
            );
        }
        SettingItem::WallsColor => {
            panorama_color_row(
                ui,
                "walls_color",
                "Arena Walls Color",
                None,
                &mut state.draft.colors.walls,
                committed.colors.walls,
            );
        }
        SettingItem::TargetColorPresets => {
            targets::render_target_color_presets_row(
                ui,
                &mut state.draft.colors.target,
                committed.colors.target,
            );
        }
        SettingItem::TargetColor => {
            panorama_color_row(
                ui,
                "target_color",
                "Target Color",
                Some("Primary color across all tasks"),
                &mut state.draft.colors.target,
                committed.colors.target,
            );
        }
        SettingItem::TargetTexture => {
            targets::render_target_texture_row(
                ui,
                &mut state.draft.target.texture,
                committed.target.texture,
            );
        }
        SettingItem::TargetOpacity => {
            let mut pct = (state.draft.target.opacity * 100.0).round() as u32;
            let base_pct = (committed.target.opacity * 100.0).round() as u32;
            panorama_slider_u32_row(
                ui,
                "target_opacity",
                "Target Opacity",
                Some("Transparency percentage"),
                &mut pct,
                base_pct,
                10..=100,
                "%",
                None,
            );
            state.draft.target.opacity = (pct as f32 * 0.01).clamp(0.10, 1.0);
        }
        SettingItem::TargetStroke => {
            panorama_toggle_row(
                ui,
                "target_stroke",
                "Target Stroke",
                Some("Crisp outline border around targets"),
                &mut state.draft.target.stroke,
                committed.target.stroke,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::TargetStrokeColor => {
            ui.add_enabled_ui(state.draft.target.stroke, |ui| {
                panorama_color_row(
                    ui,
                    "target_stroke_color",
                    "Stroke Color",
                    Some("Custom outline border RGB tint"),
                    &mut state.draft.target.stroke_color,
                    committed.target.stroke_color,
                );
            });
        }
        SettingItem::TargetOuterGlow => {
            panorama_toggle_row(
                ui,
                "target_outer_glow",
                "Outer Glow",
                Some("Luminous halo around target edges"),
                &mut state.draft.target.outer_glow,
                committed.target.outer_glow,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::TargetGlowColor => {
            ui.add_enabled_ui(state.draft.target.outer_glow, |ui| {
                panorama_color_row(
                    ui,
                    "target_glow_color",
                    "Glow Color",
                    Some("Custom outer halo RGB tint"),
                    &mut state.draft.target.glow_color,
                    committed.target.glow_color,
                );
            });
        }
        SettingItem::UiAccent => {
            panorama_color_row(
                ui,
                "ui_accent",
                "UI Accent Color",
                Some("Active controls & telemetry"),
                &mut state.draft.appearance.accent,
                committed.appearance.accent,
            );
        }
        SettingItem::Sensitivity => {
            panorama_slider_f32_row(
                ui,
                "sens",
                "Mouse Sensitivity",
                None,
                &mut state.draft.sens,
                committed.sens,
                0.1..=10.0,
                2,
                "",
            );
        }
        SettingItem::FovH => {
            panorama_slider_f32_row(
                ui,
                "fov_h",
                "Horizontal Field of View",
                Some("Degrees"),
                &mut state.draft.fov_h,
                committed.fov_h,
                60.0..=130.0,
                1,
                "°",
            );
        }
        SettingItem::CrosshairSize => {
            panorama_slider_f32_row(
                ui,
                "xhair_size",
                "Length / Size",
                None,
                &mut state.draft.crosshair.size,
                committed.crosshair.size,
                1.0..=40.0,
                1,
                " px",
            );
        }
        SettingItem::CrosshairThickness => {
            panorama_slider_f32_row(
                ui,
                "xhair_thickness",
                "Thickness",
                None,
                &mut state.draft.crosshair.thickness,
                committed.crosshair.thickness,
                1.0..=10.0,
                1,
                " px",
            );
        }
        SettingItem::CrosshairGap => {
            panorama_slider_f32_row(
                ui,
                "xhair_gap",
                "Center Gap",
                None,
                &mut state.draft.crosshair.gap,
                committed.crosshair.gap,
                0.0..=30.0,
                1,
                " px",
            );
        }
        SettingItem::CrosshairStyle => {
            let mut val = state.draft.crosshair.style;
            panorama_dropdown_row(
                ui,
                state,
                "xhair_style",
                "Crosshair Style",
                None,
                &mut val,
                committed.crosshair.style,
                &[
                    (CrosshairStyle::Dot, CrosshairStyle::Dot.as_str()),
                    (CrosshairStyle::Cross, CrosshairStyle::Cross.as_str()),
                    (CrosshairStyle::Circle, CrosshairStyle::Circle.as_str()),
                    (CrosshairStyle::T, CrosshairStyle::T.as_str()),
                ],
            );
            state.draft.crosshair.style = val;
        }
        SettingItem::CrosshairColor => {
            panorama_color_row(
                ui,
                "xhair_color",
                "Crosshair Color",
                None,
                &mut state.draft.crosshair.color,
                committed.crosshair.color,
            );
        }
        SettingItem::CrosshairOutline => {
            panorama_toggle_row(
                ui,
                "xhair_outline",
                "Crosshair Outline",
                Some("Improves visibility on bright walls"),
                &mut state.draft.crosshair.outline,
                committed.crosshair.outline,
                "ENABLED",
                "DISABLED",
            );
        }
        SettingItem::GunHand => {
            ui.add_enabled_ui(state.draft.show_gun, |ui| {
                gun::render_gun_hand_row(ui, &mut state.draft.gun.hand, committed.gun.hand);
            });
        }
        SettingItem::GunOffsetX => {
            ui.add_enabled_ui(state.draft.show_gun, |ui| {
                let mut x_cm = state.draft.gun.offset_x * 100.0;
                let base_cm = committed.gun.offset_x * 100.0;
                panorama_slider_f32_row(
                    ui,
                    "gun_offset_x",
                    "Position X",
                    Some("Horizontal shift"),
                    &mut x_cm,
                    base_cm,
                    -12.0..=12.0,
                    1,
                    " cm",
                );
                state.draft.gun.offset_x = (x_cm * 0.01).clamp(-0.12, 0.12);
            });
        }
        SettingItem::GunOffsetY => {
            ui.add_enabled_ui(state.draft.show_gun, |ui| {
                let mut y_cm = state.draft.gun.offset_y * 100.0;
                let base_cm = committed.gun.offset_y * 100.0;
                panorama_slider_f32_row(
                    ui,
                    "gun_offset_y",
                    "Position Y",
                    Some("Vertical shift"),
                    &mut y_cm,
                    base_cm,
                    -12.0..=12.0,
                    1,
                    " cm",
                );
                state.draft.gun.offset_y = (y_cm * 0.01).clamp(-0.12, 0.12);
            });
        }
        SettingItem::GunOpacity => {
            ui.add_enabled_ui(state.draft.show_gun, |ui| {
                let mut pct = (state.draft.gun.opacity * 100.0).round() as u32;
                let base_pct = (committed.gun.opacity * 100.0).round() as u32;
                panorama_slider_u32_row(
                    ui,
                    "gun_opacity",
                    "Opacity",
                    Some("Viewmodel transparency"),
                    &mut pct,
                    base_pct,
                    10..=100,
                    "%",
                    None,
                );
                state.draft.gun.opacity = (pct as f32 * 0.01).clamp(0.10, 1.0);
            });
        }
        SettingItem::GunColorPresets => {
            ui.add_enabled_ui(state.draft.show_gun, |ui| {
                gun::render_gun_color_presets_row(ui, &mut state.draft.gun, &committed.gun);
            });
        }
        SettingItem::GunCustomColor => {
            ui.add_enabled_ui(state.draft.show_gun, |ui| {
                gun::render_gun_custom_color_row(ui, &mut state.draft.gun, &committed.gun);
            });
        }
    }
}

/// Wide panoramic crosshair preview viewport with selectable arena backdrop tone.
fn render_crosshair_stage(
    ui: &mut egui::Ui,
    cfg: &CrosshairCfg,
    backdrop: &mut CrosshairBackdrop,
) {
    let pal = theme::palette();
    let w = ui.available_width();
    let h = 132.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());

    let (bg_top, bg_bot, grid_col, text_col) = match *backdrop {
        CrosshairBackdrop::Dark => (
            Color32::from_rgb(12, 16, 24),
            Color32::from_rgb(20, 26, 38),
            Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            Color32::from_rgba_unmultiplied(220, 230, 244, 150),
        ),
        CrosshairBackdrop::Slate => (
            Color32::from_rgb(66, 76, 92),
            Color32::from_rgb(84, 96, 114),
            Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            Color32::from_rgba_unmultiplied(245, 248, 252, 195),
        ),
        CrosshairBackdrop::Bright => (
            Color32::from_rgb(214, 222, 234),
            Color32::from_rgb(232, 238, 246),
            Color32::from_rgba_unmultiplied(15, 23, 42, 18),
            Color32::from_rgba_unmultiplied(15, 23, 42, 170),
        ),
    };

    let cr = CornerRadius::same(pal.radius_md.min(12));
    let p = ui.painter_at(rect);
    theme::paint_rounded_gradient(&p, rect, pal.radius_md.min(12) as f32, bg_top, bg_top, bg_bot, bg_bot);

    // Subtle calibration grid lines
    let step = 24.0;
    let mut x = rect.center().x % step;
    while x < rect.width() {
        let px = rect.left() + x;
        p.line_segment([pos2(px, rect.top()), pos2(px, rect.bottom())], Stroke::new(1.0, grid_col));
        x += step;
    }
    let mut y = rect.center().y % step;
    while y < rect.height() {
        let py = rect.top() + y;
        p.line_segment([pos2(rect.left(), py), pos2(rect.right(), py)], Stroke::new(1.0, grid_col));
        y += step;
    }

    // Center crosshair rendered clipped to the preview viewport
    let clipped = ui.painter_at(rect.shrink(4.0));
    draw_crosshair(&clipped, rect.center(), cfg);

    // Subtle top-left badge
    p.text(
        pos2(rect.left() + 14.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        format!("LIVE PREVIEW · {}", cfg.style.as_str().to_uppercase()),
        fonts::bold(10.0),
        text_col,
    );

    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }

    // Top-right backdrop tone selector pills
    let pill_bar = Rect::from_min_max(
        pos2(rect.right() - 160.0, rect.top() + 8.0),
        pos2(rect.right() - 10.0, rect.top() + 30.0),
    );
    let mut bar_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(pill_bar)
            .layout(Layout::right_to_left(Align::Center)),
    );
    bar_ui.spacing_mut().item_spacing.x = 4.0;
    for tone in CrosshairBackdrop::ALL.into_iter().rev() {
        let active = *backdrop == tone;
        let (r, resp) = bar_ui.allocate_exact_size(vec2(44.0, 20.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let h = bar_ui
            .ctx()
            .animate_bool_responsive(Id::new(("xhair_bg_pill", tone.label())), resp.hovered());
        let fill = if active {
            pal.accent
        } else {
            theme::with_alpha(pal.surface, (165.0 + h * 55.0).round() as u8)
        };
        let fg = if active {
            pal.on_accent
        } else {
            theme::lerp_color(pal.text_weak, pal.text, h)
        };
        let bp = bar_ui.painter();
        bp.rect_filled(r, CornerRadius::same(10), fill);
        bp.text(
            r.center(),
            Align2::CENTER_CENTER,
            tone.label(),
            if active { fonts::bold(10.0) } else { fonts::medium(10.0) },
            fg,
        );
        if resp.clicked() {
            *backdrop = tone;
        }
    }

    ui.add_space(6.0);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn count_search_matches(query: &str) -> usize {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return 0;
        }
        SettingItem::ALL
            .iter()
            .filter(|item| item.matches_query(&q))
            .count()
    }

    #[test]
    fn search_matches_expected_settings() {
        assert_eq!(count_search_matches("vsync"), 1);
        assert_eq!(count_search_matches("msaa"), 1);
        assert_eq!(count_search_matches("crosshair"), 6);
        assert_eq!(count_search_matches("gun"), 7);
        assert_eq!(count_search_matches("target"), 8);
        assert_eq!(count_search_matches("stroke"), 3);
        assert_eq!(count_search_matches("glow"), 2);
        assert_eq!(count_search_matches("glassy"), 1);
        assert_eq!(count_search_matches("matte"), 1);
        assert_eq!(count_search_matches("opacity"), 2);
        assert_eq!(count_search_matches("sensitivity"), 1);
        assert_eq!(count_search_matches("zzzz_no_match"), 0);
    }
}
