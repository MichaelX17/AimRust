//! Dedicated ADS Sight settings controls, live optic display preview, and tuning rows.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Rect, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

use crate::core::config::{AdsSightCfg, CrosshairCfg};
use crate::core::ui::crosshair::draw_crosshair;
use crate::core::ui::scope::draw_ads_sight;
use crate::core::ui::theme_palette::UiPalette;
use crate::core::ui::{fonts, theme};

use super::panorama::{panorama_color_row, panorama_slider_u32_row, panorama_toggle_row};
use super::state::CrosshairBackdrop;

pub use super::ads_sight_gallery::{ads_sight_controls, render_ads_sight_gallery};

/// Wide panoramic live ADS sight display viewport with selectable arena backdrop tone.
pub fn render_ads_sight_preview_stage(
    ui: &mut egui::Ui,
    cfg: &AdsSightCfg,
    crosshair: &CrosshairCfg,
    backdrop: &mut CrosshairBackdrop,
) {
    let pal = theme::palette();
    let w = ui.available_width();
    let h = 186.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());

    let (bg_top, bg_bot, grid_col, text_col) = backdrop_colors(*backdrop, pal);
    let cr = CornerRadius::same(pal.radius_md.min(12));
    let p = ui.painter_at(rect);
    theme::paint_rounded_gradient(
        &p,
        rect,
        pal.radius_md.min(12) as f32,
        bg_top,
        bg_top,
        bg_bot,
        bg_bot,
    );

    let step = 28.0;
    let mut x = rect.center().x % step;
    while x < rect.width() {
        let px = rect.left() + x;
        p.line_segment(
            [pos2(px, rect.top()), pos2(px, rect.bottom())],
            Stroke::new(1.0, grid_col),
        );
        x += step;
    }
    let mut y = rect.center().y % step;
    while y < rect.height() {
        let py = rect.top() + y;
        p.line_segment(
            [pos2(rect.left(), py), pos2(rect.right(), py)],
            Stroke::new(1.0, grid_col),
        );
        y += step;
    }

    let clipped = ui.painter_at(rect.shrink(4.0));
    draw_ads_sight(&clipped, rect.center(), 1.0, 0.56, cfg);
    draw_crosshair(&clipped, rect.center(), crosshair);

    p.text(
        pos2(rect.left() + 14.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        format!("ADS SIGHT PREVIEW · {}", cfg.style.as_str().to_uppercase()),
        fonts::bold(10.0),
        text_col,
    );
    p.text(
        pos2(rect.left() + 14.0, rect.bottom() - 14.0),
        Align2::LEFT_CENTER,
        cfg.style.short_desc(),
        fonts::regular(10.5),
        theme::with_alpha(text_col, 165),
    );

    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }

    render_backdrop_pills(ui, rect, backdrop);
    ui.add_space(6.0);
}

pub fn render_ads_scale_row(ui: &mut egui::Ui, draft: &mut AdsSightCfg, committed: &AdsSightCfg) {
    let mut pct = (draft.scale * 100.0).round() as u32;
    let base_pct = (committed.scale * 100.0).round() as u32;
    panorama_slider_u32_row(
        ui,
        "ads_sight_scale",
        "Optic Scale",
        Some("Size of the holographic sight frame"),
        &mut pct,
        base_pct,
        60..=140,
        "%",
        None,
    );
    draft.scale = (pct as f32 * 0.01).clamp(0.60, 1.40);
}

pub fn render_ads_opacity_row(ui: &mut egui::Ui, draft: &mut AdsSightCfg, committed: &AdsSightCfg) {
    let mut pct = (draft.opacity * 100.0).round() as u32;
    let base_pct = (committed.opacity * 100.0).round() as u32;
    panorama_slider_u32_row(
        ui,
        "ads_sight_opacity",
        "Optic Opacity",
        Some("Hologram brightness & transparency"),
        &mut pct,
        base_pct,
        25..=100,
        "%",
        None,
    );
    draft.opacity = (pct as f32 * 0.01).clamp(0.25, 1.0);
}

pub fn render_ads_drop_shadow_row(
    ui: &mut egui::Ui,
    draft: &mut AdsSightCfg,
    committed: &AdsSightCfg,
) {
    panorama_toggle_row(
        ui,
        "ads_sight_drop_shadow",
        "Drop Shadow",
        Some("Dark backing outline for visibility on bright walls"),
        &mut draft.drop_shadow,
        committed.drop_shadow,
        "ENABLED",
        "DISABLED",
    );
}

pub fn render_ads_drop_shadow_opacity_row(
    ui: &mut egui::Ui,
    draft: &mut AdsSightCfg,
    committed: &AdsSightCfg,
) {
    ui.add_enabled_ui(draft.drop_shadow, |ui| {
        let mut pct = (draft.drop_shadow_opacity * 100.0).round() as u32;
        let base_pct = (committed.drop_shadow_opacity * 100.0).round() as u32;
        panorama_slider_u32_row(
            ui,
            "ads_sight_shadow_opacity",
            "Drop Shadow Opacity",
            Some("Strength of the dark backing shadow"),
            &mut pct,
            base_pct,
            10..=100,
            "%",
            None,
        );
        draft.drop_shadow_opacity = (pct as f32 * 0.01).clamp(0.10, 1.0);
    });
}

pub fn render_ads_custom_color_row(
    ui: &mut egui::Ui,
    draft: &mut AdsSightCfg,
    committed: &AdsSightCfg,
) {
    panorama_toggle_row(
        ui,
        "ads_sight_custom_color",
        "Custom Sight Tint",
        Some("Override the skin's signature Valorant color"),
        &mut draft.use_custom_color,
        committed.use_custom_color,
        "CUSTOM",
        "SKIN DEFAULT",
    );
}

pub fn render_ads_color_row(ui: &mut egui::Ui, draft: &mut AdsSightCfg, committed: &AdsSightCfg) {
    ui.add_enabled_ui(draft.use_custom_color, |ui| {
        panorama_color_row(
            ui,
            "ads_sight_color",
            "Custom Tint Color",
            Some("Recreate any skin color variant"),
            &mut draft.color,
            committed.color,
        );
    });
}

fn backdrop_colors(
    backdrop: CrosshairBackdrop,
    pal: UiPalette,
) -> (Color32, Color32, Color32, Color32) {
    match backdrop {
        CrosshairBackdrop::Dark => (
            theme::lerp_color(pal.bg, Color32::BLACK, 0.35),
            theme::lerp_color(pal.surface, Color32::BLACK, 0.25),
            theme::with_alpha(Color32::WHITE, 14),
            theme::with_alpha(Color32::WHITE, 175),
        ),
        CrosshairBackdrop::Slate => (
            theme::lerp_color(pal.bg, Color32::GRAY, 0.52),
            theme::lerp_color(pal.surface, Color32::GRAY, 0.60),
            theme::with_alpha(Color32::WHITE, 22),
            theme::with_alpha(Color32::WHITE, 210),
        ),
        CrosshairBackdrop::Bright => (
            theme::lerp_color(Color32::WHITE, pal.accent, 0.10),
            theme::lerp_color(Color32::WHITE, pal.accent, 0.04),
            theme::with_alpha(Color32::BLACK, 18),
            theme::with_alpha(Color32::BLACK, 175),
        ),
    }
}

fn render_backdrop_pills(ui: &mut egui::Ui, rect: Rect, backdrop: &mut CrosshairBackdrop) {
    let pal = theme::palette();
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
            .animate_bool_responsive(Id::new(("ads_bg_pill", tone.label())), resp.hovered());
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
}
