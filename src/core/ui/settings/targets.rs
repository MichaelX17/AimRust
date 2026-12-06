//! Dedicated Targets customization controls for Panorama Settings and quick-settings panels.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Rect, RichText, Sense, Stroke,
    StrokeKind, Vec2, pos2, vec2,
};

use crate::core::config::{Settings, TargetTexture};
use crate::core::ui::{fonts, theme, widgets};

use super::components::{self, ROW_HEIGHT};
use super::panorama::panorama_row;
pub use super::target_preview::render_target_preview_stage;

/// Curated high-visibility esports target colors for 1-click customization.
pub const TARGET_COLOR_PRESETS: [([u8; 3], &str); 8] = [
    ([255, 90, 54], "Ember Orange"),
    ([0, 229, 255], "Electric Cyan"),
    ([57, 255, 20], "Neon Lime"),
    ([255, 46, 147], "Hot Magenta"),
    ([255, 214, 10], "Solar Yellow"),
    ([239, 68, 68], "Crimson Red"),
    ([168, 85, 247], "Neon Violet"),
    ([244, 246, 250], "Arctic White"),
];

/// Panorama row for switching target texture (`MATTE` | `GLASSY`) with a 1-click segmented control.
pub fn render_target_texture_row(
    ui: &mut egui::Ui,
    texture: &mut TargetTexture,
    baseline_texture: TargetTexture,
) {
    panorama_row(
        ui,
        "target_texture",
        "Target Texture",
        Some("Surface material finish"),
        *texture != baseline_texture,
        |ui, _row_hovered| {
            let pal = theme::palette();
            let seg_w = 164.0;
            let seg_h = 28.0;
            let (rect, _) = ui.allocate_exact_size(vec2(seg_w, seg_h), Sense::hover());

            let p = ui.painter();
            let cr = CornerRadius::same(pal.radius_sm.min(6));
            p.rect_filled(rect, cr, pal.recess_bg);
            if pal.border_enabled {
                p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
            }

            let half_w = (seg_w - 4.0) * 0.5;
            let options = [
                (TargetTexture::Matte, "MATTE"),
                (TargetTexture::Glassy, "GLASSY"),
            ];
            for (idx, (opt, label)) in options.into_iter().enumerate() {
                let item_rect = Rect::from_min_size(
                    pos2(rect.left() + 2.0 + idx as f32 * half_w, rect.top() + 2.0),
                    vec2(half_w, seg_h - 4.0),
                );
                let resp = ui
                    .interact(item_rect, Id::new(("target_tex_seg", idx)), Sense::click())
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                let active = *texture == opt;
                let hover = ui
                    .ctx()
                    .animate_bool_responsive(Id::new(("target_tex_hover", idx)), resp.hovered());

                let fill = if active {
                    pal.accent
                } else if hover > 0.01 {
                    theme::with_alpha(pal.surface_hover, (hover * 200.0).round() as u8)
                } else {
                    Color32::TRANSPARENT
                };
                let fg = if active {
                    pal.on_accent
                } else {
                    theme::lerp_color(pal.text_weak, pal.text, hover)
                };

                let ip = ui.painter();
                if fill.a() > 0 {
                    ip.rect_filled(item_rect, CornerRadius::same(4), fill);
                }
                ip.text(
                    item_rect.center(),
                    Align2::CENTER_CENTER,
                    label,
                    if active { fonts::bold(11.0) } else { fonts::medium(11.0) },
                    fg,
                );

                if resp.clicked() {
                    *texture = opt;
                }
            }
        },
    );
}

/// Panorama row displaying 8 clickable esports preset target color swatches.
pub fn render_target_color_presets_row(
    ui: &mut egui::Ui,
    color: &mut [u8; 3],
    baseline: [u8; 3],
) {
    panorama_row(
        ui,
        "target_color_presets",
        "Color Presets",
        Some("Quick high-contrast hues"),
        *color != baseline,
        |ui, _row_hovered| {
            let pal = theme::palette();
            ui.spacing_mut().item_spacing.x = 6.0;
            for &(rgb, name) in TARGET_COLOR_PRESETS.iter().rev() {
                let active = *color == rgb;
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                let resp = resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(name);
                let sw_col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let p = ui.painter_at(r);
                if active {
                    p.circle_stroke(r.center(), 10.0, Stroke::new(2.0, pal.text));
                } else if resp.hovered() {
                    p.circle_stroke(r.center(), 10.0, Stroke::new(1.5, pal.border_hover));
                }
                p.circle_filled(r.center(), if active { 7.2 } else { 8.2 }, sw_col);
                if resp.clicked() {
                    *color = rgb;
                }
            }
        },
    );
}

/// Compact target controls used in the Pause modal and Sandbox F1 quick-settings panel.
pub fn target_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    let row_w = ui.available_width();
    color_row(ui, row_w, "Target color", &mut settings.colors.target);

    ui.allocate_ui_with_layout(
        vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new("Texture")
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("panel_target_texture")
                    .selected_text(settings.target.texture.as_str())
                    .width(108.0)
                    .show_ui(ui, |ui| {
                        for tex in [TargetTexture::Matte, TargetTexture::Glassy] {
                            ui.selectable_value(&mut settings.target.texture, tex, tex.as_str());
                        }
                    });
            });
        },
    );

    let mut opacity_pct = (settings.target.opacity * 100.0).round() as u32;
    components::slider_row_u32(ui, "Opacity (%)", &mut opacity_pct, 10..=100, None);
    settings.target.opacity = (opacity_pct as f32 * 0.01).clamp(0.10, 1.0);

    components::toggle_row(ui, "Stroke", &mut settings.target.stroke);
    if settings.target.stroke {
        color_row(ui, row_w, "Stroke color", &mut settings.target.stroke_color);
    }

    components::toggle_row(ui, "Outer glow", &mut settings.target.outer_glow);
    if settings.target.outer_glow {
        color_row(ui, row_w, "Glow color", &mut settings.target.glow_color);
    }
}

fn color_row(ui: &mut egui::Ui, row_w: f32, label: &str, color: &mut [u8; 3]) {
    ui.allocate_ui_with_layout(
        vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(label)
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                components::color_swatch(ui, color, 56.0, 22.0);
            });
        },
    );
}
