//! Pinned animated 2D live preview stage for the Flick Assist Settings tab.
//!
//! Calls `flick_assist::draw::paint_flick_assist` directly so every toggle,
//! preset, and opacity slider previews 1:1 with in-game rendering.

use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Sense, Stroke, StrokeKind, pos2, vec2,
};

use crate::core::config::CrosshairCfg;
use crate::core::flick::{FlickAssistCfg, FlickOutcome, FlickPhase};
use crate::core::ui::crosshair::draw_crosshair;
use crate::core::ui::flick_assist::draw::{
    FlickOverlayFrame, ProjectedCue, ProjectedTrailPt, paint_flick_assist,
};
use crate::core::ui::{fonts, theme};

const CYCLE_SECS: f32 = 3.8;
const HALF_CYCLE: f32 = 1.9;

/// Renders the animated Flick Assist preview stage inside the pinned Settings header.
pub fn render_flick_assist_preview_stage(
    ui: &mut egui::Ui,
    cfg: &FlickAssistCfg,
    crosshair_cfg: &CrosshairCfg,
    target_rgb: [u8; 3],
) {
    ui.ctx().request_repaint();

    let pal = theme::palette();
    let avail = ui.available_size();
    let stage_h = avail.y.clamp(124.0, 152.0);
    let (rect, _) = ui.allocate_exact_size(vec2(avail.x, stage_h), Sense::hover());
    let p = ui.painter().with_clip_rect(rect);

    // Stage background + subtle grid
    let cr = CornerRadius::same(pal.radius_md);
    p.rect_filled(rect, cr, pal.recess_bg);
    let grid_col = theme::with_alpha(pal.grid, 95);
    let step = 28.0;
    let mut gx = rect.left() + step;
    while gx < rect.right() {
        p.line_segment([pos2(gx, rect.top()), pos2(gx, rect.bottom())], Stroke::new(1.0, grid_col));
        gx += step;
    }
    let mut gy = rect.top() + step;
    while gy < rect.bottom() {
        p.line_segment([pos2(rect.left(), gy), pos2(rect.right(), gy)], Stroke::new(1.0, grid_col));
        gy += step;
    }

    let now = ui.ctx().input(|i| i.time) as f32;
    let t_cycle = now % CYCLE_SECS;
    let second_half = t_cycle >= HALF_CYCLE;
    let local_t = if second_half { t_cycle - HALF_CYCLE } else { t_cycle };
    let u = (local_t / HALF_CYCLE).clamp(0.0, 1.0);

    // Target positions inside stage
    let cy = rect.center().y + 4.0;
    let left_pt = pos2(rect.left() + rect.width() * 0.24, cy + 8.0);
    let right_pt = pos2(rect.left() + rect.width() * 0.72, cy - 6.0);
    let next_pt = pos2(rect.left() + rect.width() * 0.52, cy - 30.0);

    let (origin, target, next_target) = if !second_half {
        (left_pt, right_pt, next_pt)
    } else {
        (right_pt, left_pt, next_pt)
    };
    let target_r = 14.0f32;
    let tgt_col = Color32::from_rgb(target_rgb[0], target_rgb[1], target_rgb[2]);

    // Draw secondary target (dimmed) and active target
    p.circle_filled(next_target, target_r * 0.72, theme::with_alpha(tgt_col, 90));
    p.circle_filled(target, target_r, tgt_col);
    p.circle_stroke(
        target,
        target_r,
        Stroke::new(1.2, theme::with_alpha(pal.text, 60)),
    );

    // Simulate curved overshoot in half 0, clean flick in half 1
    let sim_pos = |s: f32| -> (Pos2, f32, f32) {
        let dir = target - origin;
        let len = dir.length().max(1.0);
        let perp_n = vec2(-dir.y / len, dir.x / len);
        if !second_half {
            // Fast flick 0..0.46 with curve & overshoot to 1.16, then micro-correct to 1.0
            let (along, curve_px, speed) = if s < 0.46 {
                let k = s / 0.46;
                let eased = 1.0 - (1.0 - k).powi(3);
                (eased * 1.16, (k * std::f32::consts::PI).sin() * 24.0, 185.0 * (1.0 - 0.4 * k))
            } else if s < 0.72 {
                let k = (s - 0.46) / 0.26;
                let eased = 1.16 - 0.16 * (1.0 - (1.0 - k).powi(2));
                (eased, (1.0 - k) * 6.0, 52.0 * (1.0 - k) + 12.0)
            } else {
                (1.0, 0.0, 5.0)
            };
            let pos = origin + dir * along + perp_n * curve_px;
            let perp_deg = (curve_px / 9.0).abs();
            (pos, perp_deg, speed)
        } else {
            // Crisp straight flick 0..0.42, brief micro-settle 0.42..0.58, clean lock
            let (along, curve_px, speed) = if s < 0.42 {
                let k = s / 0.42;
                let eased = 1.0 - (1.0 - k).powi(3);
                (eased * 0.96, (k * std::f32::consts::PI).sin() * 4.5, 165.0 * (1.0 - 0.5 * k))
            } else if s < 0.58 {
                let k = (s - 0.42) / 0.16;
                (0.96 + 0.04 * k, (1.0 - k) * 1.5, 34.0 * (1.0 - k) + 8.0)
            } else {
                (1.0, 0.0, 4.0)
            };
            let pos = origin + dir * along + perp_n * curve_px;
            let perp_deg = (curve_px / 9.0).abs();
            (pos, perp_deg, speed)
        }
    };

    let (xhair, perp_deg, speed_deg_s) = sim_pos(u);
    let mut trail = Vec::with_capacity(18);
    for i in 0..18 {
        let back = (17 - i) as f32 * 0.014;
        let su = (u - back).max(0.0);
        let (pt, pdeg, _) = sim_pos(su);
        trail.push(ProjectedTrailPt {
            pos: pt,
            age_frac: (back / 0.25).clamp(0.0, 1.0),
            perp_deg: pdeg,
        });
    }

    let on_target = xhair.distance(target) <= target_r;
    let hesitation_frac = if !second_half && u > 0.72 {
        ((u - 0.72) / 0.14).clamp(0.0, 1.4)
    } else if second_half && u > 0.58 {
        ((u - 0.58) / 0.28).clamp(0.0, 0.7)
    } else {
        0.0
    };
    let phase = if hesitation_frac >= 1.0 {
        FlickPhase::OnTargetHesitating
    } else if on_target || xhair.distance(target) <= target_r * cfg.landing_zone_scale {
        FlickPhase::MicroCorrecting
    } else {
        FlickPhase::InitialFlick
    };

    let mut cues = Vec::new();
    if !second_half && u > 0.78 {
        let cue_age = ((u - 0.78) / 0.22).clamp(0.0, 1.0);
        cues.push(ProjectedCue {
            pos: target,
            age_frac: cue_age,
            outcome: FlickOutcome::Overshoot,
            dir: (target - origin).normalized(),
            hit: true,
        });
    } else if second_half && u > 0.74 {
        let cue_age = ((u - 0.74) / 0.26).clamp(0.0, 1.0);
        cues.push(ProjectedCue {
            pos: target,
            age_frac: cue_age,
            outcome: FlickOutcome::Perfect,
            dir: (target - origin).normalized(),
            hit: true,
        });
    }

    let frame = FlickOverlayFrame {
        crosshair: xhair,
        target_pos: Some(target),
        target_radius_px: target_r,
        origin_pos: Some(origin),
        next_target_pos: Some(next_target),
        trail,
        phase,
        speed_deg_s,
        perp_deg,
        on_target,
        hesitation_frac,
        time_s: now,
        cues,
    };

    // Always render preview cues so user can tune before flipping master enable
    paint_flick_assist(&p, &frame, cfg, &pal);
    draw_crosshair(&p, xhair, crosshair_cfg);

    // Corner status pill
    let status = if cfg.enabled {
        "LIVE PREVIEW · ACTIVE"
    } else {
        "LIVE PREVIEW · OVERLAY OFF"
    };
    let badge_col = if cfg.enabled { pal.positive } else { pal.text_subtle };
    p.text(
        pos2(rect.left() + 12.0, rect.top() + 10.0),
        Align2::LEFT_TOP,
        status,
        fonts::bold(10.0),
        badge_col,
    );
    let demo_label = if !second_half {
        "Demo: Curved Overshoot + Hesitation"
    } else {
        "Demo: Clean Flick + Shot Lock"
    };
    p.text(
        pos2(rect.right() - 12.0, rect.top() + 10.0),
        Align2::RIGHT_TOP,
        demo_label,
        fonts::regular(10.5),
        pal.text_weak,
    );

    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }
}
