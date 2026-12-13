use bevy::prelude::*;
use bevy::window::Window;
use bevy_egui::{EguiContexts, EguiPlugin, EguiPrimaryContextPass, EguiStartupSet, egui};

use crate::core::config::{AppearanceCfg, Settings};
use crate::core::state::AppState;
use crate::core::task_api::task_playing;

pub mod animated_bg;
pub mod appearance;
pub mod crosshair;
pub mod crosshair_preview;
pub mod exit_modal;
pub mod fonts;
pub mod hud;
pub mod icons;
pub mod menu;
pub mod palette;
pub mod pause;
pub mod pause_widgets;
pub mod results;
pub mod sandbox_overlay;
pub mod scope;
pub mod sens_finder;
pub mod settings;
pub mod task_select;
pub mod theme;
pub mod theme_palette;
pub mod time_select;
mod time_select_toggles;
pub mod widgets;

const APP_LOGO_SIZE: usize = 64;
const APP_LOGO_RGBA: &[u8] = include_bytes!("../../../assets/aim-rust-64.rgba");

/// Native egui texture handle for the AimRust logo (kept alive for the app lifetime).
#[derive(Resource, Default)]
pub struct AppLogo(pub Option<egui::TextureHandle>);

/// Accent color derived from `Settings.colors.background_accent`.
#[derive(Resource)]
pub struct UiAccent(pub egui::Color32);

impl Default for UiAccent {
    fn default() -> Self {
        let [r, g, b] = AppearanceCfg::default().accent;
        Self(egui::Color32::from_rgb(r, g, b))
    }
}

/// Logical page size derived from the real window (not egui's cached screen
/// rect), so the layout stays responsive when the window mode changes live.
pub fn page_size(ctx: &egui::Context, window: &Window) -> egui::Vec2 {
    let pixels_per_point = ctx.pixels_per_point().max(0.1);
    egui::vec2(window.width(), window.height())
        * (window.scale_factor() / pixels_per_point)
}

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(EguiPlugin::default());
        // Fix bevy_egui's premultiplied sRGB->linear edge darkening on light surfaces.
        if let Some(mut shaders) = app.world_mut().get_resource_mut::<Assets<Shader>>() {
            let _ = shaders.insert(
                &bevy_egui::render::EGUI_SHADER_HANDLE,
                Shader::from_wesl(
                    include_str!("egui_premul_linear.wesl"),
                    "core/ui/egui_premul_linear.wesl",
                ),
            );
        }
        app.init_resource::<UiAccent>()
            .init_resource::<AppLogo>()
            .init_resource::<palette::CommandPalette>()
            .init_resource::<menu::FeaturedTaskRotation>()
            .init_resource::<results::ResultsTransition>()
            .init_resource::<pause::PauseUiState>()
            .init_resource::<pause::PendingRestart>()
            .init_resource::<sandbox_overlay::SandboxOverlayState>()
            .add_systems(
                Startup,
                (install_fonts_startup, sync_app_logo)
                    .chain()
                    .after(EguiStartupSet::InitContexts),
            )
            .add_systems(OnEnter(AppState::Menu), menu::advance_featured_task)
            .add_systems(OnEnter(AppState::Countdown), palette::close_palette)
            .add_systems(OnEnter(AppState::Paused), pause::reset_pause_state)
            .add_systems(OnExit(AppState::Playing), sandbox_overlay::reset_sandbox_overlay)
            .add_systems(OnEnter(AppState::Menu), sandbox_overlay::reset_sandbox_last_event)
            .add_systems(
                OnEnter(AppState::Results),
                (
                    sandbox_overlay::reset_sandbox_last_event,
                    results::reset_results_transition,
                ),
            )
            .add_systems(
                EguiPrimaryContextPass,
                (
                    apply_theme,
                    sync_app_logo,
                    menu::menu_ui.run_if(in_state(AppState::Menu)),
                    appearance::appearance_screen.run_if(in_state(AppState::Appearance)),
                    settings::settings_screen.run_if(in_state(AppState::Settings)),
                    task_select::task_select_ui.run_if(in_state(AppState::TaskSelect)),
                    time_select::time_select_ui.run_if(in_state(AppState::TimeSelect)),
                    sens_finder::sens_finder_setup_ui.run_if(in_state(AppState::SensFinderSetup)),
                    sens_finder::sens_finder_results_ui
                        .run_if(in_state(AppState::SensFinderResults)),
                    palette::palette_ui.run_if(in_menu_shell),
                    hud::hud_ui.run_if(in_gameplay_or_paused),
                    hud::countdown_ui.run_if(in_state(AppState::Countdown)),
                    sens_finder::sens_finder_hud_ui.run_if(in_state(AppState::SensFinderPlaying)),
                    sens_finder::sens_finder_pause_ui.run_if(in_state(AppState::SensFinderPaused)),
                    crosshair::crosshair_ui.run_if(in_gameplay),
                    scope::scope_ui.run_if(in_gameplay),
                    sandbox_overlay::sandbox_debug_overlay.run_if(task_playing("sandbox")),
                    sandbox_overlay::sandbox_settings_window.run_if(task_playing("sandbox")),
                    pause::pause_ui.run_if(in_state(AppState::Paused)),
                    results::results_ui.run_if(in_state(AppState::Results)),
                )
                    .chain(),
            )
            .add_systems(
                Update,
                (
                    menu::tick_featured_task.run_if(in_state(AppState::Menu)),
                    results::tick_results_transition.run_if(in_state(AppState::Results)),
                    pause::handle_pending_restart.run_if(in_state(AppState::Menu)),
                    pause::esc_pause.run_if(in_state(AppState::Playing)),
                    pause::esc_resume.run_if(in_state(AppState::Paused)),
                    (
                        sandbox_overlay::track_sandbox_events,
                        sandbox_overlay::toggle_sandbox_panel,
                    )
                        .run_if(task_playing("sandbox")),
                ),
            );
    }
}

fn install_fonts_startup(mut contexts: EguiContexts) {
    if let Ok(ctx) = contexts.ctx_mut() {
        fonts::install(ctx);
    }
}

fn sync_app_logo(mut logo: ResMut<AppLogo>, mut contexts: EguiContexts) {
    if logo.0.is_some() {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let color_image =
        egui::ColorImage::from_rgba_unmultiplied([APP_LOGO_SIZE, APP_LOGO_SIZE], APP_LOGO_RGBA);
    let handle = ctx.load_texture("aimrust_app_logo", color_image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(egui::Id::new(menu::sidebar::APP_LOGO_KEY), handle.id()));
    logo.0 = Some(handle);
}

fn in_menu_shell(state: Res<State<AppState>>) -> bool {
    matches!(
        *state.get(),
        AppState::Menu | AppState::Appearance | AppState::TaskSelect | AppState::Settings
            | AppState::TimeSelect | AppState::SensFinderSetup | AppState::SensFinderResults
    )
}

fn in_gameplay(state: Res<State<AppState>>) -> bool {
    matches!(*state.get(), AppState::Playing | AppState::Countdown | AppState::SensFinderPlaying)
}

fn in_gameplay_or_paused(state: Res<State<AppState>>) -> bool {
    matches!(*state.get(), AppState::Playing | AppState::Countdown | AppState::Paused)
}

/// Applies the live Dark/Light theme and custom colors from `Settings.appearance`;
/// re-runs only when `appearance` changes or custom fonts finish binding.
fn apply_theme(
    settings: Res<Settings>,
    mut clear_color: ResMut<ClearColor>,
    mut contexts: EguiContexts,
    mut accent: ResMut<UiAccent>,
    mut last_appearance: Local<Option<AppearanceCfg>>,
    mut styles_have_custom_fonts: Local<bool>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    fonts::install(ctx);
    let fonts_ready = fonts::sync_ready(ctx);

    let cfg = settings.appearance;
    if *last_appearance == Some(cfg) && (!fonts_ready || *styles_have_custom_fonts) {
        return;
    }

    let pal = theme_palette::update_from_appearance(&cfg);
    clear_color.0 = Color::srgb_u8(pal.bg.r(), pal.bg.g(), pal.bg.b());
    accent.0 = pal.accent;

    ctx.set_visuals(theme_visuals(&pal));
    ctx.all_styles_mut(|style| {
        use egui::TextStyle;
        style.text_styles.insert(TextStyle::Heading, fonts::bold(24.0));
        style.text_styles.insert(TextStyle::Body, fonts::regular(13.5));
        style.text_styles.insert(TextStyle::Button, fonts::medium(13.5));
        style.text_styles.insert(TextStyle::Small, fonts::regular(11.5));
        style.text_styles.insert(TextStyle::Monospace, fonts::mono(12.5));
        style.spacing.item_spacing = egui::vec2(10.0, 8.0);
        style.spacing.button_padding = egui::vec2(14.0, 7.0);
        style.spacing.window_margin = egui::Margin::same(16);
        style.spacing.menu_margin = egui::Margin::same(10);
        style.spacing.interact_size = egui::vec2(42.0, 32.0);
        style.spacing.scroll = egui::style::ScrollStyle::solid();
    });
    *last_appearance = Some(cfg);
    if fonts_ready {
        *styles_have_custom_fonts = true;
    }
}

fn theme_visuals(pal: &theme_palette::UiPalette) -> egui::Visuals {
    use egui::{Color32, CornerRadius, Stroke};

    let mut visuals = if pal.dark_mode {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    visuals.dark_mode = pal.dark_mode;
    visuals.override_text_color = Some(pal.text);
    visuals.panel_fill = pal.bg;
    visuals.window_fill = pal.surface;
    visuals.faint_bg_color = pal.surface_2;
    visuals.extreme_bg_color = pal.surface_2;
    visuals.code_bg_color = pal.surface_2;
    visuals.text_edit_bg_color = Some(pal.surface_2);
    visuals.window_corner_radius = CornerRadius::same(pal.radius_lg);
    visuals.menu_corner_radius = CornerRadius::same(pal.radius_md);
    let border_stroke = if pal.border_enabled {
        Stroke::new(1.0, pal.border)
    } else {
        Stroke::NONE
    };
    let hover_stroke = if pal.border_enabled {
        Stroke::new(1.0, pal.border_hover)
    } else {
        Stroke::NONE
    };
    visuals.window_stroke = border_stroke;
    let shadow_alpha = if pal.dark_mode { 150 } else { 36 };
    visuals.window_shadow = egui::epaint::Shadow {
        offset: [0, 12],
        blur: 32,
        spread: 0,
        color: Color32::from_black_alpha(shadow_alpha),
    };
    visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(shadow_alpha.saturating_sub(10)),
    };
    visuals.selection.bg_fill = theme::with_alpha(pal.accent, if pal.dark_mode { 75 } else { 64 });
    visuals.selection.stroke = Stroke::new(1.0, pal.accent);
    visuals.hyperlink_color = pal.accent;

    visuals.widgets.noninteractive.bg_fill = pal.surface;
    visuals.widgets.noninteractive.weak_bg_fill = pal.surface;
    visuals.widgets.noninteractive.bg_stroke = border_stroke;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, pal.text_weak);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(pal.radius_md);

    visuals.widgets.inactive.bg_fill = pal.surface_2;
    visuals.widgets.inactive.weak_bg_fill = pal.surface_2;
    visuals.widgets.inactive.bg_stroke = border_stroke;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, pal.text);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(pal.radius_md);

    visuals.widgets.hovered.bg_fill = pal.surface_hover;
    visuals.widgets.hovered.weak_bg_fill = pal.surface_hover;
    visuals.widgets.hovered.bg_stroke = hover_stroke;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, pal.text);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(pal.radius_md);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.weak_bg_fill = pal.accent;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0, pal.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0, pal.on_accent);
    visuals.widgets.active.corner_radius = CornerRadius::same(pal.radius_md);

    visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
    visuals
}
