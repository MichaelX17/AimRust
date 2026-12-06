//! Dedicated Gun Customization controls and live FPS viewmodel preview stage.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Pos2, Rect, RichText, Sense, Shape,
    Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::config::{GunCfg, GunHand, Settings};
use crate::core::ui::{fonts, theme, widgets};

use super::components::{self, ROW_HEIGHT};
use super::panorama::panorama_row;

/// Curated esports finishes for 1-click gun customization.
pub const GUN_COLOR_PRESETS: [([u8; 3], &str); 8] = [
    ([165, 220, 235], "Glacial Ice"),
    ([236, 239, 244], "Arctic White"),
    ([45, 51, 64], "Carbon Slate"),
    ([239, 68, 68], "Crimson"),
    ([245, 205, 91], "Refined Gold"),
    ([52, 211, 153], "Esports Mint"),
    ([59, 130, 246], "Cobalt Blue"),
    ([168, 85, 247], "Neon Violet"),
];

/// Live 16:9 stylized FPS viewmodel preview reflecting handedness, X/Y offset, opacity, and finish.
pub fn render_gun_preview_stage(ui: &mut egui::Ui, show_gun: bool, cfg: &mut GunCfg) {
    let pal = theme::palette();
    let w = ui.available_width();
    let h = 118.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());

    let cr = CornerRadius::same(pal.radius_md.min(12));
    let p = ui.painter_at(rect);
    let bg_top = if pal.dark_mode {
        Color32::from_rgb(11, 15, 23)
    } else {
        Color32::from_rgb(224, 232, 242)
    };
    let bg_bot = if pal.dark_mode {
        Color32::from_rgb(20, 27, 40)
    } else {
        Color32::from_rgb(206, 216, 230)
    };
    theme::paint_rounded_gradient(
        &p,
        rect,
        pal.radius_md.min(12) as f32,
        bg_top,
        bg_top,
        bg_bot,
        bg_bot,
    );

    // Subtle FPS horizon & center reticle cues
    let horizon_y = rect.center().y + 4.0;
    let grid_col = if pal.dark_mode {
        Color32::from_rgba_unmultiplied(255, 255, 255, 16)
    } else {
        Color32::from_rgba_unmultiplied(15, 23, 42, 20)
    };
    p.line_segment(
        [pos2(rect.left(), horizon_y), pos2(rect.right(), horizon_y)],
        Stroke::new(1.0, grid_col),
    );
    p.line_segment(
        [
            pos2(rect.center().x, rect.top() + 18.0),
            pos2(rect.center().x, rect.bottom() - 14.0),
        ],
        Stroke::new(1.0, grid_col),
    );

    // Subtle center crosshair dot for spatial reference
    let c = rect.center();
    let ret_col = theme::with_alpha(pal.accent, 150);
    p.line_segment([c - vec2(6.0, 0.0), c - vec2(2.0, 0.0)], Stroke::new(1.4, ret_col));
    p.line_segment([c + vec2(2.0, 0.0), c + vec2(6.0, 0.0)], Stroke::new(1.4, ret_col));
    p.line_segment([c - vec2(0.0, 6.0), c - vec2(0.0, 2.0)], Stroke::new(1.4, ret_col));
    p.line_segment([c + vec2(0.0, 2.0), c + vec2(0.0, 6.0)], Stroke::new(1.4, ret_col));

    // Stylized perspective pistol silhouette positioned by hand + X/Y offsets
    let hand_sign = cfg.hand.sign();
    let base_dx = hand_sign * (rect.width() * 0.16).clamp(62.0, 118.0);
    let shift_x = (cfg.offset_x / 0.12) * 58.0;
    let shift_y = -(cfg.offset_y / 0.12) * 28.0;
    let anchor = pos2(
        (rect.center().x + base_dx + shift_x).clamp(rect.left() + 44.0, rect.right() - 44.0),
        (rect.bottom() - 24.0 + shift_y).clamp(rect.top() + 34.0, rect.bottom() - 4.0),
    );

    let alpha_f = if show_gun {
        cfg.opacity.clamp(0.10, 1.0)
    } else {
        0.16
    };
    let [r, g, b] = if cfg.use_custom_color {
        cfg.color
    } else {
        [118, 128, 146]
    };
    let body_col = Color32::from_rgba_unmultiplied(r, g, b, (alpha_f * 245.0).round() as u8);
    let slide_col = Color32::from_rgba_unmultiplied(
        ((r as f32) * 0.78) as u8,
        ((g as f32) * 0.78) as u8,
        ((b as f32) * 0.78) as u8,
        (alpha_f * 255.0).round() as u8,
    );
    let rim_col = Color32::from_rgba_unmultiplied(255, 255, 255, (alpha_f * 95.0).round() as u8);

    paint_pistol_silhouette(&p, anchor, hand_sign, body_col, slide_col, rim_col);

    // Top-left live HUD label
    let pct = (cfg.opacity.clamp(0.10, 1.0) * 100.0).round() as u32;
    let status = if show_gun {
        format!(
            "VIEWMODEL PREVIEW · {} · {}%",
            cfg.hand.as_str().to_uppercase(),
            pct
        )
    } else {
        "VIEWMODEL PREVIEW · HIDDEN".to_owned()
    };
    let badge_col = if pal.dark_mode {
        Color32::from_rgba_unmultiplied(220, 230, 244, 165)
    } else {
        Color32::from_rgba_unmultiplied(15, 23, 42, 175)
    };
    p.text(
        pos2(rect.left() + 14.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        status,
        fonts::bold(10.0),
        badge_col,
    );

    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }

    // Quick Center Position button when X or Y offset is non-zero
    if cfg.offset_x.abs() > 1e-4 || cfg.offset_y.abs() > 1e-4 {
        let btn_rect = Rect::from_min_max(
            pos2(rect.right() - 104.0, rect.top() + 8.0),
            pos2(rect.right() - 10.0, rect.top() + 28.0),
        );
        let mut btn_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(btn_rect)
                .layout(Layout::right_to_left(Align::Center)),
        );
        let (r, resp) = btn_ui.allocate_exact_size(vec2(92.0, 20.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let h = btn_ui
            .ctx()
            .animate_bool_responsive(Id::new("gun_center_offset_btn"), resp.hovered());
        let bp = btn_ui.painter();
        bp.rect_filled(
            r,
            CornerRadius::same(10),
            theme::with_alpha(pal.surface, (175.0 + h * 65.0).round() as u8),
        );
        bp.text(
            r.center(),
            Align2::CENTER_CENTER,
            "Reset Offset",
            fonts::medium(10.0),
            theme::lerp_color(pal.text_weak, pal.text, h),
        );
        if resp.clicked() {
            cfg.offset_x = 0.0;
            cfg.offset_y = 0.0;
        }
    }

    ui.add_space(6.0);
}

fn paint_pistol_silhouette(
    p: &egui::Painter,
    anchor: Pos2,
    hand_sign: f32,
    body_col: Color32,
    slide_col: Color32,
    rim_col: Color32,
) {
    // Local coordinates oriented pointing toward screen center; `hand_sign` mirrors horizontally.
    let pt = |x: f32, y: f32| pos2(anchor.x + x * hand_sign, anchor.y + y);

    // Grip descending from receiver
    p.add(Shape::convex_polygon(
        vec![pt(10.0, 2.0), pt(32.0, 6.0), pt(40.0, 34.0), pt(16.0, 34.0)],
        slide_col,
        Stroke::new(1.0, rim_col),
    ));

    // Upper slide converging slightly toward the barrel tip (perspective feel)
    p.add(Shape::convex_polygon(
        vec![
            pt(-46.0, -24.0),
            pt(28.0, -10.0),
            pt(32.0, 6.0),
            pt(-44.0, -11.0),
        ],
        body_col,
        Stroke::new(1.0, rim_col),
    ));

    // Top sight rail highlight
    p.line_segment(
        [pt(-45.0, -24.0), pt(27.0, -10.0)],
        Stroke::new(1.6, rim_col),
    );
}

/// Panorama row for switching weapon side (`LEFT` | `RIGHT`) with a 1-click segmented control.
pub fn render_gun_hand_row(ui: &mut egui::Ui, hand: &mut GunHand, baseline_hand: GunHand) {
    panorama_row(
        ui,
        "gun_hand",
        "Viewmodel Side",
        Some("Dominant hand"),
        *hand != baseline_hand,
        |ui, _row_hovered| {
            let pal = theme::palette();
            let enabled = ui.is_enabled();
            let seg_w = 148.0;
            let seg_h = 28.0;
            let (rect, _) = ui.allocate_exact_size(vec2(seg_w, seg_h), Sense::hover());

            let p = ui.painter();
            let cr = CornerRadius::same(pal.radius_sm.min(6));
            p.rect_filled(rect, cr, pal.recess_bg);
            if pal.border_enabled {
                p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
            }

            let half_w = (seg_w - 4.0) * 0.5;
            let options = [(GunHand::Left, "LEFT"), (GunHand::Right, "RIGHT")];
            for (idx, (opt, label)) in options.into_iter().enumerate() {
                let item_rect = Rect::from_min_size(
                    pos2(rect.left() + 2.0 + idx as f32 * half_w, rect.top() + 2.0),
                    vec2(half_w, seg_h - 4.0),
                );
                let resp = ui.interact(
                    item_rect,
                    Id::new(("gun_hand_seg", idx)),
                    if enabled { Sense::click() } else { Sense::hover() },
                );
                let resp = if enabled {
                    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
                } else {
                    resp
                };
                let active = *hand == opt;
                let hover = if enabled {
                    ui.ctx()
                        .animate_bool_responsive(Id::new(("gun_hand_hover", idx)), resp.hovered())
                } else {
                    0.0
                };

                let fill = if active {
                    if enabled {
                        pal.accent
                    } else {
                        pal.accent.gamma_multiply(0.35)
                    }
                } else if hover > 0.01 {
                    theme::with_alpha(pal.surface_hover, (hover * 200.0).round() as u8)
                } else {
                    Color32::TRANSPARENT
                };
                let fg = if active {
                    pal.on_accent
                } else if !enabled {
                    pal.text_subtle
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

                if enabled && resp.clicked() {
                    *hand = opt;
                }
            }
        },
    );
}

/// Panorama row displaying `ORIGINAL` finish pill + 8 clickable preset color swatches.
pub fn render_gun_color_presets_row(ui: &mut egui::Ui, cfg: &mut GunCfg, baseline: &GunCfg) {
    let modified = cfg.use_custom_color != baseline.use_custom_color
        || (cfg.use_custom_color && cfg.color != baseline.color);
    panorama_row(
        ui,
        "gun_color_presets",
        "Color Presets",
        Some("Original or quick finish"),
        modified,
        |ui, _row_hovered| {
            let pal = theme::palette();
            let enabled = ui.is_enabled();

            // Right-to-left layout: render swatches from right to left, then `ORIGINAL` pill on left
            ui.spacing_mut().item_spacing.x = 6.0;
            for &(rgb, name) in GUN_COLOR_PRESETS.iter().rev() {
                let active = cfg.use_custom_color && cfg.color == rgb;
                let (r, mut resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
                if enabled {
                    resp = resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(name);
                }
                let sw_col = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                let p = ui.painter_at(r);
                if active {
                    p.circle_stroke(r.center(), 10.0, Stroke::new(2.0, pal.text));
                } else if enabled && resp.hovered() {
                    p.circle_stroke(r.center(), 10.0, Stroke::new(1.5, pal.border_hover));
                }
                let fill = if enabled {
                    sw_col
                } else {
                    sw_col.gamma_multiply(0.4)
                };
                p.circle_filled(r.center(), if active { 7.2 } else { 8.2 }, fill);
                if enabled && resp.clicked() {
                    cfg.use_custom_color = true;
                    cfg.color = rgb;
                }
            }

            ui.add_space(4.0);

            // `ORIGINAL` texture pill
            let orig_active = !cfg.use_custom_color;
            let (orig_rect, mut orig_resp) =
                ui.allocate_exact_size(vec2(74.0, 24.0), Sense::click());
            if enabled {
                orig_resp = orig_resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text("Use original pistol texture");
            }
            let hover = if enabled {
                ui.ctx()
                    .animate_bool_responsive(Id::new("gun_orig_pill"), orig_resp.hovered())
            } else {
                0.0
            };
            let fill = if orig_active {
                if enabled {
                    pal.accent
                } else {
                    pal.accent.gamma_multiply(0.35)
                }
            } else {
                theme::lerp_color(pal.surface_2, pal.surface_hover, hover)
            };
            let fg = if orig_active {
                pal.on_accent
            } else if !enabled {
                pal.text_subtle
            } else {
                theme::lerp_color(pal.text_weak, pal.text, hover)
            };
            let op = ui.painter();
            op.rect_filled(orig_rect, CornerRadius::same(12), fill);
            if !orig_active && pal.border_enabled {
                op.rect_stroke(
                    orig_rect,
                    CornerRadius::same(12),
                    Stroke::new(1.0, theme::lerp_color(pal.border, pal.border_hover, hover)),
                    StrokeKind::Inside,
                );
            }
            op.text(
                orig_rect.center(),
                Align2::CENTER_CENTER,
                "ORIGINAL",
                if orig_active { fonts::bold(10.0) } else { fonts::medium(10.0) },
                fg,
            );
            if enabled && orig_resp.clicked() {
                cfg.use_custom_color = false;
            }
        },
    );
}

/// Panorama row for picking any custom RGB color (automatically activates custom color mode).
pub fn render_gun_custom_color_row(ui: &mut egui::Ui, cfg: &mut GunCfg, baseline: &GunCfg) {
    let modified = cfg.use_custom_color && (cfg.color != baseline.color || !baseline.use_custom_color);
    panorama_row(
        ui,
        "gun_custom_color",
        "Custom Color",
        Some("Pick any RGB paint tint"),
        modified,
        |ui, _row_hovered| {
            let pal = theme::palette();
            let before = cfg.color;
            components::color_swatch(ui, &mut cfg.color, 54.0, 24.0);
            if cfg.color != before {
                cfg.use_custom_color = true;
            }
            let hex = if cfg.use_custom_color {
                format!("#{:02X}{:02X}{:02X}", cfg.color[0], cfg.color[1], cfg.color[2])
            } else {
                "ORIGINAL".to_owned()
            };
            ui.label(
                RichText::new(hex)
                    .font(fonts::mono(12.0))
                    .color(if cfg.use_custom_color {
                        pal.text_weak
                    } else {
                        pal.text_subtle
                    }),
            );
        },
    );
}

/// Compact gun controls used in the Pause modal and Sandbox F1 quick-settings panel.
pub fn gun_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    components::toggle_row(ui, "Show gun", &mut settings.show_gun);
    ui.add_enabled_ui(settings.show_gun, |ui| {
        let row_w = ui.available_width();
        ui.allocate_ui_with_layout(
            vec2(row_w, ROW_HEIGHT),
            Layout::left_to_right(Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new("Side")
                            .size(13.0)
                            .color(widgets::text_weak()),
                    )
                    .truncate(),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("panel_gun_hand")
                        .selected_text(settings.gun.hand.as_str())
                        .width(108.0)
                        .show_ui(ui, |ui| {
                            for hand in [GunHand::Right, GunHand::Left] {
                                ui.selectable_value(&mut settings.gun.hand, hand, hand.as_str());
                            }
                        });
                });
            },
        );

        let mut x_cm = settings.gun.offset_x * 100.0;
        components::slider_row(ui, "Offset X (cm)", &mut x_cm, -12.0..=12.0, 1, None);
        settings.gun.offset_x = (x_cm * 0.01).clamp(-0.12, 0.12);

        let mut y_cm = settings.gun.offset_y * 100.0;
        components::slider_row(ui, "Offset Y (cm)", &mut y_cm, -12.0..=12.0, 1, None);
        settings.gun.offset_y = (y_cm * 0.01).clamp(-0.12, 0.12);

        let mut opacity_pct = (settings.gun.opacity * 100.0).round() as u32;
        components::slider_row_u32(ui, "Opacity (%)", &mut opacity_pct, 10..=100, None);
        settings.gun.opacity = (opacity_pct as f32 * 0.01).clamp(0.10, 1.0);

        components::toggle_row(ui, "Custom color", &mut settings.gun.use_custom_color);
        if settings.gun.use_custom_color {
            ui.allocate_ui_with_layout(
                vec2(row_w, ROW_HEIGHT),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add(
                        egui::Label::new(
                            RichText::new("Gun color")
                                .size(13.0)
                                .color(widgets::text_weak()),
                        )
                        .truncate(),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        components::color_swatch(ui, &mut settings.gun.color, 56.0, 22.0);
                    });
                },
            );
        }
    });
}
