//! Color Palette & Surface customization controls, Visual Detail sliders/toggles,
//! and Live Interface Preview card for the Appearance screen.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Pos2, RichText, Sense, Stroke, StrokeKind,
    Vec2, pos2, vec2,
};

use super::section_card;
use crate::core::config::{AppearanceCfg, CornerStyle};
use crate::core::ui::icons::Icon;
use crate::core::ui::settings::components as settings_cmp;
use crate::core::ui::{fonts, theme, widgets};

const ACCENT_SWATCHES: [([u8; 3], &str); 8] = [
    ([165, 220, 235], "Glacial Ice"),
    ([56, 189, 248], "Sky Cyan"),
    ([37, 99, 235], "Cobalt Blue"),
    ([167, 139, 250], "Nord Lavender"),
    ([244, 114, 182], "Neon Rose"),
    ([249, 115, 22], "Tangerine"),
    ([245, 205, 91], "Refined Gold"),
    ([52, 211, 153], "Esports Mint"),
];

const HIGHLIGHT_SWATCHES: [([u8; 3], &str); 6] = [
    ([245, 205, 91], "Refined Gold"),
    ([217, 119, 6], "Warm Amber"),
    ([56, 189, 248], "Ice Cyan"),
    ([244, 114, 182], "Rose"),
    ([52, 211, 153], "Emerald"),
    ([234, 88, 12], "Ember"),
];

const DARK_BORDER_SWATCHES: [([u8; 3], &str); 6] = [
    ([36, 43, 56], "Nord Hairline"),
    ([58, 70, 92], "Steel Slate"),
    ([92, 108, 136], "Mist Grey"),
    ([165, 220, 235], "Glacial Ice"),
    ([245, 205, 91], "Refined Gold"),
    ([167, 139, 250], "Nord Lavender"),
];

const LIGHT_BORDER_SWATCHES: [([u8; 3], &str); 6] = [
    ([210, 220, 232], "Frost Hairline"),
    ([166, 181, 200], "Cool Slate"),
    ([112, 130, 154], "Graphite"),
    ([14, 132, 199], "Sky Blue"),
    ([217, 119, 6], "Warm Amber"),
    ([109, 92, 214], "Deep Violet"),
];

pub fn render_colors_card(ui: &mut egui::Ui, width: f32, draft: &mut AppearanceCfg) {
    section_card(
        ui,
        width,
        Icon::Palette,
        widgets::target_yellow(),
        "Color Palette & Surfaces",
        "Fine-tune primary accent, record highlights, and optional custom backgrounds",
        |ui| {
            // 1. Primary Accent
            color_picker_row(
                ui,
                "Primary Accent",
                "Active nav tabs, focus rings, toggles, and score trends",
                &mut draft.accent,
            );
            ui.add_space(8.0);
            swatch_strip(ui, &ACCENT_SWATCHES, &mut draft.accent);

            ui.add_space(16.0);
            theme::divider(ui);
            ui.add_space(14.0);

            // 2. Highlight / Records Color
            color_picker_row(
                ui,
                "Highlight & Records",
                "Personal bests, target charts, and trophy badges",
                &mut draft.highlight,
            );
            ui.add_space(8.0);
            swatch_strip(ui, &HIGHLIGHT_SWATCHES, &mut draft.highlight);

            ui.add_space(16.0);
            theme::divider(ui);
            ui.add_space(14.0);

            // 3. Optional Custom Canvas & Panel Surfaces
            let pal = theme::palette();
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new("Custom Canvas & Panels")
                            .font(fonts::medium(13.0))
                            .color(pal.text),
                    );
                    ui.label(
                        RichText::new("Override base theme colors (text contrast adapts automatically)")
                            .font(fonts::regular(11.0))
                            .color(pal.text_subtle),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    settings_cmp::toggle_switch(ui, &mut draft.custom_surfaces);
                });
            });

            if draft.custom_surfaces {
                ui.add_space(12.0);
                color_picker_row(
                    ui,
                    "Canvas Background",
                    "Outer window backdrop behind all panels",
                    &mut draft.canvas_color,
                );
                ui.add_space(10.0);
                color_picker_row(
                    ui,
                    "Panel Surface",
                    "Main card fill (hover, tiles & borders derive from this)",
                    &mut draft.surface_color,
                );
            }
        },
    );
}

pub fn render_detail_card(ui: &mut egui::Ui, width: f32, draft: &mut AppearanceCfg) {
    section_card(
        ui,
        width,
        Icon::Sliders,
        widgets::accent_cyan(),
        "Surface & Visual Detail",
        "Adjust card geometry, atmospheric lighting, and border finish",
        |ui| {
            let pal = theme::palette();

            // 1. Corner Roundness segmented pill selector
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Corner Roundness")
                        .font(fonts::medium(13.0))
                        .color(pal.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}px", draft.corner_style.radii().0))
                            .font(fonts::mono(11.5))
                            .color(pal.text_subtle),
                    );
                });
            });
            ui.add_space(8.0);
            corner_style_selector(ui, &mut draft.corner_style);

            ui.add_space(16.0);
            theme::divider(ui);
            ui.add_space(14.0);

            // 2. Ambient Glow Intensity slider
            let glow_pct = (draft.ambient_glow * 100.0).round() as u32;
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Ambient Glow")
                        .font(fonts::medium(13.0))
                        .color(pal.text),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{glow_pct}%"))
                            .font(fonts::mono(12.0))
                            .color(pal.accent),
                    );
                });
            });
            ui.add_space(6.0);
            let slider_w = ui.available_width().max(80.0);
            ui.scope(|ui| {
                ui.spacing_mut().slider_width = slider_w;
                ui.visuals_mut().selection.bg_fill = pal.accent;
                ui.visuals_mut().widgets.inactive.bg_fill = pal.surface_2;
                ui.visuals_mut().widgets.hovered.bg_fill = pal.accent;
                ui.visuals_mut().widgets.active.bg_fill = pal.accent;
                ui.add(egui::Slider::new(&mut draft.ambient_glow, 0.0..=1.0).show_value(false));
            });

            ui.add_space(14.0);
            theme::divider(ui);
            ui.add_space(12.0);

            // 3. Card & Item Strokes toggle + optional Stroke Color picker
            detail_toggle_row(
                ui,
                "Card & Item Strokes",
                "Show outline stroke around cards, tiles, and controls",
                &mut draft.border_enabled,
            );
            if draft.border_enabled {
                ui.add_space(10.0);
                color_picker_row(
                    ui,
                    "Stroke Color",
                    "Outline color for all panels, tiles, and buttons",
                    &mut draft.border_color,
                );
                ui.add_space(8.0);
                let swatches = if pal.dark_mode {
                    &DARK_BORDER_SWATCHES
                } else {
                    &LIGHT_BORDER_SWATCHES
                };
                ui.horizontal(|ui| {
                    swatch_strip(ui, swatches, &mut draft.border_color);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let def = AppearanceCfg::default_border_for_mode(draft.mode);
                        if draft.border_color != def
                            && theme::pill_action(
                                ui,
                                None,
                                "Auto",
                                theme::ButtonTone::Secondary,
                                24.0,
                            )
                            .clicked()
                        {
                            draft.border_color = def;
                        }
                    });
                });
            }

            ui.add_space(12.0);
            theme::divider(ui);
            ui.add_space(12.0);

            // 4. Glass Specular Rim toggle
            detail_toggle_row(
                ui,
                "Glass Specular Rim",
                "Subtle 1px top highlight edge on panels",
                &mut draft.specular_rim,
            );
        },
    );
}

pub fn render_preview_card(ui: &mut egui::Ui, width: f32) {
    section_card(
        ui,
        width,
        Icon::Dashboard,
        widgets::positive(),
        "Live Component Preview",
        "Instant showcase of buttons, glass cards, and telemetry styling",
        |ui| {
            let pal = theme::palette();

            // 1. Mini button row
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                let _ = theme::pill_action(ui, Some(Icon::Play), "Play Now", theme::ButtonTone::Primary, 34.0);
                let _ = theme::pill_action(ui, Some(Icon::Sparkles), "Accent", theme::ButtonTone::Accent, 34.0);
                let _ = theme::pill_action(ui, Some(Icon::Sliders), "Secondary", theme::ButtonTone::Secondary, 34.0);
            });

            ui.add_space(14.0);

            // 2. Mini recessed telemetry showcase bar
            let avail_w = ui.available_width();
            let (rect, _) = ui.allocate_exact_size(vec2(avail_w, 72.0), Sense::hover());
            let p = ui.painter_at(rect);
            let cr = CornerRadius::same(pal.radius_md);
            p.rect_filled(rect, cr, pal.recess_bg);
            if pal.border_enabled {
                p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
            }

            if pal.ambient_glow > 0.01 {
                let a = ((if pal.dark_mode { 28.0 } else { 32.0 }) * pal.ambient_glow).round() as u8;
                theme::paint_rounded_gradient(
                    &p,
                    rect.shrink(0.5),
                    (pal.radius_md as f32 - 0.5).max(0.0),
                    theme::with_alpha(pal.accent, a),
                    Color32::TRANSPARENT,
                    theme::with_alpha(pal.highlight, (a as f32 * 0.7) as u8),
                    Color32::TRANSPARENT,
                );
            }

            p.text(
                pos2(rect.left() + 14.0, rect.top() + 20.0),
                Align2::LEFT_CENTER,
                "AIM RATING",
                fonts::bold(9.5),
                pal.text_subtle,
            );
            p.text(
                pos2(rect.left() + 14.0, rect.bottom() - 22.0),
                Align2::LEFT_CENTER,
                "1,420",
                fonts::mono(20.0),
                pal.text,
            );

            // Mini sparkline on the right side
            let spark_left = rect.left() + (rect.width() * 0.44).max(110.0);
            let spark_right = rect.right() - 16.0;
            if spark_right > spark_left + 32.0 {
                let samples = [0.22, 0.45, 0.38, 0.62, 0.58, 0.84, 0.92];
                let pts: Vec<Pos2> = samples
                    .iter()
                    .enumerate()
                    .map(|(i, &v)| {
                        let t = i as f32 / (samples.len() - 1) as f32;
                        pos2(
                            spark_left + (spark_right - spark_left) * t,
                            rect.bottom() - 16.0 - (rect.height() - 32.0) * v,
                        )
                    })
                    .collect();
                p.add(egui::Shape::line(pts.clone(), Stroke::new(2.0, pal.accent_glow)));
                if let Some(&last) = pts.last() {
                    p.circle_filled(last, 4.0, pal.highlight);
                    p.circle_stroke(last, 4.0, Stroke::new(1.5, pal.surface));
                }
            }
        },
    );
}

pub(super) fn color_picker_row(ui: &mut egui::Ui, label: &str, subtitle: &str, color: &mut [u8; 3]) {
    let pal = theme::palette();
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(label).font(fonts::medium(13.0)).color(pal.text));
            ui.label(
                RichText::new(subtitle)
                    .font(fonts::regular(11.0))
                    .color(pal.text_subtle),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            settings_cmp::color_swatch(ui, color, 48.0, 24.0);
            let hex = format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
            ui.label(
                RichText::new(hex)
                    .font(fonts::mono(11.5))
                    .color(pal.text_weak),
            );
        });
    });
}

pub(super) fn swatch_strip(ui: &mut egui::Ui, swatches: &[([u8; 3], &str)], current: &mut [u8; 3]) {
    let pal = theme::palette();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        for &(rgb, name) in swatches {
            let active = *current == rgb;
            let (rect, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
            let resp = resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(name);
            let c = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
            let p = ui.painter_at(rect);
            if active {
                p.circle_stroke(rect.center(), 11.0, Stroke::new(2.0, pal.text));
            } else if resp.hovered() {
                p.circle_stroke(rect.center(), 11.0, Stroke::new(1.5, pal.border_hover));
            }
            p.circle_filled(rect.center(), if active { 8.0 } else { 9.0 }, c);
            if resp.clicked() {
                *current = rgb;
            }
        }
    });
}

fn corner_style_selector(ui: &mut egui::Ui, current: &mut CornerStyle) {
    let pal = theme::palette();
    let total_w = ui.available_width();
    let count = CornerStyle::ALL.len() as f32;
    let gap = 6.0;
    let btn_w = ((total_w - gap * (count - 1.0)) / count).floor().max(54.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = gap;
        for style in CornerStyle::ALL {
            let active = *current == style;
            let (rect, resp) = ui.allocate_exact_size(vec2(btn_w, 32.0), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

            let fill = if active {
                pal.accent
            } else {
                theme::lerp_color(pal.surface_2, pal.surface_hover, hover)
            };
            let fg = if active {
                pal.on_accent
            } else {
                theme::lerp_color(pal.text_weak, pal.text, hover)
            };
            let stroke = if active {
                pal.accent
            } else {
                theme::lerp_color(pal.border, pal.border_hover, hover)
            };
            let cr = CornerRadius::same(style.radii().2);
            let p = ui.painter_at(rect);
            p.rect_filled(rect, cr, fill);
            if active || pal.border_enabled {
                p.rect_stroke(rect, cr, Stroke::new(1.0, stroke), StrokeKind::Inside);
            }
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                style.as_str(),
                if active { fonts::bold(11.5) } else { fonts::medium(11.5) },
                fg,
            );
            if resp.clicked() {
                *current = style;
            }
        }
    });
}

fn detail_toggle_row(ui: &mut egui::Ui, label: &str, subtitle: &str, value: &mut bool) {
    let pal = theme::palette();
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(label).font(fonts::medium(13.0)).color(pal.text));
            ui.label(
                RichText::new(subtitle)
                    .font(fonts::regular(11.0))
                    .color(pal.text_subtle),
            );
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            settings_cmp::toggle_switch(ui, value);
        });
    });
}
