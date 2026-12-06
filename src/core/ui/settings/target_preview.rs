//! Live panoramic preview viewport for target color, texture finish, opacity, and outer glow.

use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Sense, Stroke, StrokeKind, pos2, vec2,
};

use crate::core::config::{TargetCfg, TargetTexture};
use crate::core::ui::{fonts, theme};

/// Live panoramic target preview reflecting base color, Matte/Glassy finish, opacity, and outer glow.
pub fn render_target_preview_stage(ui: &mut egui::Ui, color_rgb: [u8; 3], cfg: &TargetCfg) {
    let pal = theme::palette();
    let w = ui.available_width();
    let h = 128.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());

    let cr = CornerRadius::same(pal.radius_md.min(12));
    let p = ui.painter_at(rect);
    let bg_top = if pal.dark_mode {
        Color32::from_rgb(11, 15, 23)
    } else {
        Color32::from_rgb(36, 44, 58)
    };
    let bg_bot = if pal.dark_mode {
        Color32::from_rgb(20, 27, 40)
    } else {
        Color32::from_rgb(52, 62, 78)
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

    // Subtle arena grid behind targets so opacity changes are immediately visible
    let grid_col = Color32::from_rgba_unmultiplied(255, 255, 255, 18);
    let step = 22.0;
    let mut x = rect.left() + step;
    while x < rect.right() {
        p.line_segment(
            [pos2(x, rect.top()), pos2(x, rect.bottom())],
            Stroke::new(1.0, grid_col),
        );
        x += step;
    }
    let mut y = rect.top() + step;
    while y < rect.bottom() {
        p.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(1.0, grid_col),
        );
        y += step;
    }

    // Primary + companion preview orbs
    let center = pos2(rect.center().x, rect.center().y + 6.0);
    paint_preview_orb(&p, center, 30.0, color_rgb, cfg);
    paint_preview_orb(&p, center + vec2(-84.0, 4.0), 17.0, color_rgb, cfg);
    paint_preview_orb(&p, center + vec2(84.0, -4.0), 21.0, color_rgb, cfg);

    // Top-left live telemetry badge
    let pct = (cfg.opacity.clamp(0.10, 1.0) * 100.0).round() as u32;
    let stroke_tag = if cfg.stroke { " · STROKE" } else { "" };
    let glow_tag = if cfg.outer_glow { " · GLOW" } else { "" };
    let status = format!(
        "TARGET PREVIEW · {} · {}%{}{}",
        cfg.texture.as_str().to_uppercase(),
        pct,
        stroke_tag,
        glow_tag
    );
    p.text(
        pos2(rect.left() + 14.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        status,
        fonts::bold(10.0),
        Color32::from_rgba_unmultiplied(220, 230, 244, 175),
    );

    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }

    ui.add_space(6.0);
}

fn paint_preview_orb(
    p: &egui::Painter,
    center: Pos2,
    radius: f32,
    rgb: [u8; 3],
    cfg: &TargetCfg,
) {
    let opacity = cfg.opacity.clamp(0.10, 1.0);

    // Optional soft multi-ring outer glow halo
    if cfg.outer_glow {
        let [gr, gg, gb] = cfg.glow_color;
        for (scale, alpha) in [(1.42, 24), (1.28, 52), (1.16, 98), (1.07, 155)] {
            p.circle_filled(
                center,
                radius * scale,
                Color32::from_rgba_unmultiplied(gr, gg, gb, alpha),
            );
        }
    }

    let shade = |mul: f32, a_mul: f32| {
        Color32::from_rgba_unmultiplied(
            (rgb[0] as f32 * mul).clamp(0.0, 255.0) as u8,
            (rgb[1] as f32 * mul).clamp(0.0, 255.0) as u8,
            (rgb[2] as f32 * mul).clamp(0.0, 255.0) as u8,
            (opacity * a_mul * 255.0).round().clamp(1.0, 255.0) as u8,
        )
    };

    match cfg.texture {
        TargetTexture::Matte => {
            p.circle_filled(center, radius, shade(0.72, 1.0));
            p.circle_filled(
                center + vec2(-radius * 0.14, -radius * 0.14),
                radius * 0.80,
                shade(0.92, 0.85),
            );
            p.circle_filled(
                center + vec2(-radius * 0.24, -radius * 0.24),
                radius * 0.48,
                shade(1.04, 0.45),
            );
        }
        TargetTexture::Glassy => {
            p.circle_filled(center, radius, shade(0.62, 1.0));
            p.circle_filled(
                center + vec2(-radius * 0.10, -radius * 0.10),
                radius * 0.86,
                shade(0.96, 0.88),
            );
            p.circle_filled(
                center + vec2(-radius * 0.22, -radius * 0.24),
                radius * 0.48,
                Color32::from_rgba_unmultiplied(
                    rgb[0].saturating_add(45),
                    rgb[1].saturating_add(45),
                    rgb[2].saturating_add(45),
                    (opacity * 125.0).round() as u8,
                ),
            );
            p.circle_filled(
                center + vec2(-radius * 0.34, -radius * 0.36),
                radius * 0.22,
                Color32::from_rgba_unmultiplied(255, 255, 255, (opacity * 215.0).round() as u8),
            );
            p.circle_filled(
                center + vec2(-radius * 0.16, -radius * 0.50),
                radius * 0.08,
                Color32::from_rgba_unmultiplied(255, 255, 255, (opacity * 170.0).round() as u8),
            );
        }
    }

    if cfg.stroke {
        let [sr, sg, sb] = cfg.stroke_color;
        let stroke_alpha = if opacity >= 0.995 {
            255
        } else {
            (opacity * 0.90 * 255.0).round().clamp(1.0, 255.0) as u8
        };
        let stroke_w = (radius * 0.085).clamp(1.4, 2.6);
        p.circle_stroke(
            center,
            radius + stroke_w * 0.4,
            Stroke::new(stroke_w, Color32::from_rgba_unmultiplied(sr, sg, sb, stroke_alpha)),
        );
    }
}
