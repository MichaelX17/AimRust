//! Shared egui crosshair renderer used by both in-game gameplay and the Settings live preview.

use bevy::prelude::*;
use bevy_egui::{EguiContexts, egui};
use egui::{Color32, CornerRadius, Id, LayerId, Order, Pos2, Rect, Stroke};

use crate::core::ads::AdsState;
use crate::core::config::{CrosshairCfg, CrosshairStyle, Settings};

/// Renders the configured crosshair centered on screen during gameplay (hidden in ADS).
pub fn crosshair_ui(
    mut contexts: EguiContexts,
    settings: Res<Settings>,
    ads: Res<AdsState>,
) {
    if ads.progress > 0.4 {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let center = ctx.content_rect().center();
    let painter = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("crosshair_overlay")));
    draw_crosshair(&painter, center, &settings.crosshair);
}

/// Paints a crosshair of any style centered at `center`, honoring `cfg.outline`.
pub fn draw_crosshair(painter: &egui::Painter, center: Pos2, cfg: &CrosshairCfg) {
    let col = Color32::from_rgb(cfg.color[0], cfg.color[1], cfg.color[2]);
    let outline_col = Color32::BLACK;
    let outline = cfg.outline;

    let draw_bar = |p_min: Pos2, p_max: Pos2| {
        let bar_rect = Rect::from_min_max(p_min, p_max);
        if outline {
            painter.rect_filled(bar_rect.expand(1.0), CornerRadius::ZERO, outline_col);
        }
        painter.rect_filled(bar_rect, CornerRadius::ZERO, col);
    };

    let size = cfg.size.max(1.0);
    let thick = cfg.thickness.max(1.0);
    let gap = cfg.gap.max(0.0);
    let half_thick = thick * 0.5;

    match cfg.style {
        CrosshairStyle::Dot => {
            draw_bar(
                center - egui::vec2(half_thick, half_thick),
                center + egui::vec2(half_thick, half_thick),
            );
        }
        CrosshairStyle::Cross => {
            draw_bar(
                egui::pos2(center.x - half_thick, center.y - gap - size),
                egui::pos2(center.x + half_thick, center.y - gap),
            );
            draw_bar(
                egui::pos2(center.x - half_thick, center.y + gap),
                egui::pos2(center.x + half_thick, center.y + gap + size),
            );
            draw_bar(
                egui::pos2(center.x - gap - size, center.y - half_thick),
                egui::pos2(center.x - gap, center.y + half_thick),
            );
            draw_bar(
                egui::pos2(center.x + gap, center.y - half_thick),
                egui::pos2(center.x + gap + size, center.y + half_thick),
            );
        }
        CrosshairStyle::Circle => {
            if outline {
                painter.circle_stroke(center, size * 0.5, Stroke::new(thick + 2.0, outline_col));
            }
            painter.circle_stroke(center, size * 0.5, Stroke::new(thick, col));
        }
        CrosshairStyle::T => {
            draw_bar(
                egui::pos2(center.x - half_thick, center.y + gap),
                egui::pos2(center.x + half_thick, center.y + gap + size),
            );
            draw_bar(
                egui::pos2(center.x - gap - size, center.y - half_thick),
                egui::pos2(center.x - gap, center.y + half_thick),
            );
            draw_bar(
                egui::pos2(center.x + gap, center.y - half_thick),
                egui::pos2(center.x + gap + size, center.y + half_thick),
            );
        }
    }
}
