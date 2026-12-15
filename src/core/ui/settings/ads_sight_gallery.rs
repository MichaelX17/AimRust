//! Visual 18-sight Valorant ADS gallery picker with live mini-previews.

use bevy_egui::egui::{
    self, Align, Align2, CornerRadius, Id, Layout, Rect, RichText, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

use crate::core::config::{AdsSightCfg, AdsSightStyle, Settings};
use crate::core::ui::scope::draw_ads_sight;
use crate::core::ui::{fonts, theme, widgets};

use super::components::{self, ROW_GAP, ROW_HEIGHT};

/// Interactive visual gallery of all 18 Valorant-inspired ADS sights with live mini-previews.
pub fn render_ads_sight_gallery(
    ui: &mut egui::Ui,
    cfg: &mut AdsSightCfg,
    baseline_style: AdsSightStyle,
) {
    let pal = theme::palette();
    let avail_w = ui.available_width();
    let cols: usize = if avail_w >= 640.0 {
        3
    } else if avail_w >= 380.0 {
        2
    } else {
        1
    };
    let gap = 8.0;
    let card_w = ((avail_w - gap * (cols.saturating_sub(1) as f32)) / cols as f32)
        .floor()
        .max(120.0);
    let card_h = 84.0;

    ui.add_space(6.0);
    for row in AdsSightStyle::ALL.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for &style in row {
                let selected = cfg.style == style;
                let (rect, resp) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::click());
                let resp = resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(style.short_desc());
                let hover = ui.ctx().animate_bool_responsive(
                    Id::new(("ads_sight_card", style)),
                    resp.hovered(),
                );

                let cr = CornerRadius::same(pal.radius_sm.min(8));
                let bg = if selected {
                    theme::with_alpha(pal.accent, if pal.dark_mode { 28 } else { 36 })
                } else {
                    theme::lerp_color(pal.recess_bg, pal.surface_hover, hover * 0.75)
                };
                let p = ui.painter_at(rect);
                p.rect_filled(rect, cr, bg);

                let well = Rect::from_min_max(
                    pos2(rect.left() + 6.0, rect.top() + 6.0),
                    pos2(rect.right() - 6.0, rect.bottom() - 24.0),
                );
                p.rect_filled(
                    well,
                    CornerRadius::same(5),
                    if pal.dark_mode {
                        theme::with_alpha(pal.bg, 210)
                    } else {
                        theme::with_alpha(pal.text, 225)
                    },
                );

                let preview_cfg = AdsSightCfg {
                    style,
                    scale: 1.0,
                    opacity: 1.0,
                    use_custom_color: cfg.use_custom_color,
                    color: cfg.color,
                    drop_shadow: cfg.drop_shadow,
                    drop_shadow_opacity: cfg.drop_shadow_opacity,
                };
                let clipped = ui.painter_at(well.shrink(2.0));
                draw_ads_sight(&clipped, well.center(), 1.0, 0.19, &preview_cfg);

                let label_col = if selected {
                    pal.text
                } else {
                    theme::lerp_color(pal.text_weak, pal.text, hover)
                };
                p.text(
                    pos2(rect.center().x, rect.bottom() - 12.0),
                    Align2::CENTER_CENTER,
                    style.as_str(),
                    if selected {
                        fonts::bold(10.8)
                    } else {
                        fonts::medium(10.8)
                    },
                    label_col,
                );

                let border_col = if selected {
                    pal.accent
                } else if hover > 0.05 {
                    theme::lerp_color(pal.border, pal.border_hover, hover)
                } else {
                    pal.border
                };
                let border_w = if selected { 1.6 } else { 1.0 };
                if selected || pal.border_enabled {
                    p.rect_stroke(rect, cr, Stroke::new(border_w, border_col), StrokeKind::Inside);
                }

                if selected && style != baseline_style {
                    p.circle_filled(pos2(rect.right() - 12.0, rect.top() + 12.0), 3.0, pal.highlight);
                }

                if resp.clicked() {
                    cfg.style = style;
                }
            }
        });
        ui.add_space(gap);
    }
}

/// Compact ADS Sight controls used inside the Pause modal and Sandbox debug panel.
pub fn ads_sight_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    let row_w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(vec2(row_w, 84.0), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(8), widgets::surface_2());
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, widgets::border()),
        StrokeKind::Inside,
    );
    let clipped = ui.painter_at(rect.shrink(3.0));
    draw_ads_sight(&clipped, rect.center(), 1.0, 0.28, &settings.ads_sight);

    ui.add_space(ROW_GAP);
    ui.allocate_ui_with_layout(
        vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new("Sight Style")
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("pause_ads_sight_style")
                    .selected_text(settings.ads_sight.style.as_str())
                    .width(156.0)
                    .show_ui(ui, |ui| {
                        for style in AdsSightStyle::ALL {
                            ui.selectable_value(
                                &mut settings.ads_sight.style,
                                style,
                                style.as_str(),
                            );
                        }
                    });
            });
        },
    );

    components::slider_row(ui, "Scale", &mut settings.ads_sight.scale, 0.60..=1.40, 2, None);
    components::slider_row(ui, "Opacity", &mut settings.ads_sight.opacity, 0.25..=1.00, 2, None);
    components::toggle_row(ui, "Drop Shadow", &mut settings.ads_sight.drop_shadow);
    if settings.ads_sight.drop_shadow {
        components::slider_row(
            ui,
            "Shadow Opacity",
            &mut settings.ads_sight.drop_shadow_opacity,
            0.10..=1.00,
            2,
            None,
        );
    }
    components::toggle_row(ui, "Custom Tint", &mut settings.ads_sight.use_custom_color);
    if settings.ads_sight.use_custom_color {
        ui.allocate_ui_with_layout(
            vec2(row_w, ROW_HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new("Sight Color")
                            .size(13.0)
                            .color(widgets::text_weak()),
                    )
                    .truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    components::color_swatch(ui, &mut settings.ads_sight.color, 56.0, 22.0);
                });
            },
        );
    }
}
