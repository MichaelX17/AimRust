//! Shared 2D `egui::Painter` primitives for all 10 Flick Assist visual cues.
//!
//! Used by both the live gameplay overlay and the Settings animated preview stage
//! to guarantee 1:1 visual parity.

use bevy_egui::egui::{self, Align2, Color32, Pos2, Rect, Stroke, Vec2, pos2, vec2};

use crate::core::flick::{FlickAssistCfg, FlickOutcome, FlickPhase};
use crate::core::ui::theme_palette::UiPalette;
use crate::core::ui::{fonts, theme};

/// Projected 2D point in the live crosshair trail.
#[derive(Clone, Copy, Debug)]
pub struct ProjectedTrailPt {
    pub pos: Pos2,
    pub age_frac: f32,
    pub perp_deg: f32,
}

/// Projected 2D transient feedback cue (overshoot / undershoot / perfect).
#[derive(Clone, Copy, Debug)]
pub struct ProjectedCue {
    pub pos: Pos2,
    pub age_frac: f32,
    pub outcome: FlickOutcome,
    pub dir: Vec2,
    pub hit: bool,
}

/// Complete 2D screen-space snapshot rendered by [`paint_flick_assist`].
#[derive(Clone, Debug)]
pub struct FlickOverlayFrame {
    pub crosshair: Pos2,
    pub target_pos: Option<Pos2>,
    pub target_radius_px: f32,
    pub origin_pos: Option<Pos2>,
    pub next_target_pos: Option<Pos2>,
    pub trail: Vec<ProjectedTrailPt>,
    pub phase: FlickPhase,
    pub speed_deg_s: f32,
    pub perp_deg: f32,
    pub on_target: bool,
    pub hesitation_frac: f32,
    pub time_s: f32,
    pub cues: Vec<ProjectedCue>,
}

/// Paints all enabled Flick Assist cues for `frame` using semantic `UiPalette` colors.
pub fn paint_flick_assist(
    painter: &egui::Painter,
    frame: &FlickOverlayFrame,
    cfg: &FlickAssistCfg,
    pal: &UiPalette,
) {
    let cfg = cfg.sanitized();
    let amber = theme::lerp_color(pal.highlight, pal.negative, 0.35);

    // 10. Next-target chain (drawn furthest back)
    if let (Some(target), Some(next)) = (frame.target_pos, frame.next_target_pos) {
        let a = cfg.cue_alpha(cfg.next_target_chain);
        if a > 0.01 {
            paint_dashed_line(painter, target, next, 5.0, 6.0, Stroke::new(1.25, alpha(pal.text_weak, a * 0.65)));
            painter.circle_stroke(next, (frame.target_radius_px * 0.55).clamp(7.0, 22.0), Stroke::new(1.2, alpha(pal.text_weak, a * 0.7)));
        }
    }

    // 1. Optimal straight path line
    if let (Some(origin), Some(target)) = (frame.origin_pos, frame.target_pos) {
        let a = cfg.cue_alpha(cfg.path_line);
        if a > 0.01 && origin.distance(target) > 10.0 {
            paint_dashed_line(painter, origin, target, 7.0, 5.0, Stroke::new(1.5, alpha(pal.accent, a * 0.72)));
            painter.circle_filled(origin, 2.5, alpha(pal.accent, a * 0.6));
        }
    }

    // 2. Live fading trail ribbon (+ 3. Deviation color shift if enabled)
    let trail_a = cfg.cue_alpha(cfg.live_trail);
    let dev_a = cfg.cue_alpha(cfg.deviation_cue);
    if trail_a > 0.01 && frame.trail.len() >= 2 {
        for pair in frame.trail.windows(2) {
            let (p0, p1) = (pair[0], pair[1]);
            if p0.pos.distance(p1.pos) > 320.0 {
                continue;
            }
            let fade = (1.0 - p1.age_frac).clamp(0.0, 1.0);
            let center_atten = ((p1.pos.distance(frame.crosshair) - 4.0) / 14.0).clamp(0.3, 1.0);
            let col = if dev_a > 0.01 {
                let t = ((p1.perp_deg.abs() - 0.8) / 2.2).clamp(0.0, 1.0);
                theme::lerp_color(pal.accent, pal.negative, t)
            } else {
                pal.accent
            };
            let width = 1.2 + fade * 2.2;
            painter.line_segment(
                [p0.pos, p1.pos],
                Stroke::new(width, alpha(col, trail_a * fade * center_atten)),
            );
        }
    }

    // 3. Perpendicular deviation error band from crosshair to ideal path
    if dev_a > 0.01
        && let (Some(origin), Some(target)) = (frame.origin_pos, frame.target_pos)
        && frame.perp_deg.abs() > 0.6
    {
        let seg = target - origin;
        let len_sq = seg.length_sq();
        if len_sq > 25.0 {
            let t = ((frame.crosshair - origin).dot(seg) / len_sq).clamp(0.0, 1.0);
            let foot = origin + seg * t;
            let err_px = frame.crosshair.distance(foot);
            if err_px > 4.0 && err_px < 260.0 {
                let sev = ((frame.perp_deg.abs() - 0.6) / 2.4).clamp(0.0, 1.0);
                let col = theme::lerp_color(amber, pal.negative, sev);
                painter.line_segment(
                    [foot, frame.crosshair],
                    Stroke::new(1.75, alpha(col, dev_a * (0.45 + 0.5 * sev))),
                );
                painter.circle_filled(foot, 2.2, alpha(col, dev_a * 0.8));
            }
        }
    }

    // Target-anchored cues (4, 5, 6, 8, 9)
    if let Some(target) = frame.target_pos {
        let r = frame.target_radius_px.clamp(8.0, 96.0);

        // 4. Landing zone outer ring
        let lz_a = cfg.cue_alpha(cfg.landing_zone_ring);
        if lz_a > 0.01 {
            paint_dashed_circle(painter, target, r * cfg.landing_zone_scale, 16, Stroke::new(1.3, alpha(pal.accent, lz_a * 0.65)));
        }

        // 5. Micro-correction pulsing inner halo
        let micro_a = cfg.cue_alpha(cfg.micro_correct_halo);
        if micro_a > 0.01 && frame.phase == FlickPhase::MicroCorrecting {
            let pulse = 0.5 + 0.5 * (frame.time_s * 9.0).sin();
            painter.circle_stroke(target, r * (1.12 + 0.12 * pulse), Stroke::new(2.0, alpha(pal.highlight, micro_a * (0.55 + 0.35 * pulse))));
        }

        // 6. Compact speed gauge beside target
        let spd_a = cfg.cue_alpha(cfg.speed_gauge);
        if spd_a > 0.01 {
            let bar_h = (r * 1.6).clamp(24.0, 56.0);
            let bar_x = target.x + r * cfg.landing_zone_scale.max(1.2) + 8.0;
            let bar_top = target.y - bar_h * 0.5;
            let track = Rect::from_min_size(pos2(bar_x, bar_top), vec2(4.0, bar_h));
            painter.rect_filled(track, 2.0, alpha(pal.surface_2, spd_a * 0.75));
            let frac = (frame.speed_deg_s / 200.0).clamp(0.0, 1.0);
            let fill_h = (bar_h * frac).max(2.0);
            let fill_rect = Rect::from_min_size(
                pos2(bar_x, track.bottom() - fill_h),
                vec2(4.0, fill_h),
            );
            let spd_col = if frame.speed_deg_s >= 75.0 {
                pal.positive
            } else if frame.speed_deg_s >= 28.0 {
                amber
            } else {
                pal.text_weak
            };
            painter.rect_filled(fill_rect, 2.0, alpha(spd_col, spd_a * 0.92));
        }

        // 8. Shot timing lock ring when on-target
        let lock_a = cfg.cue_alpha(cfg.shot_timing_ring);
        if lock_a > 0.01 && frame.on_target {
            let col = if frame.hesitation_frac >= 0.85 {
                amber
            } else {
                pal.positive
            };
            painter.circle_stroke(target, r + 3.5, Stroke::new(2.2, alpha(col, lock_a * 0.92)));
        }

        // 9. Hesitation warning icon above target
        let hes_a = cfg.cue_alpha(cfg.hesitation_icon);
        if hes_a > 0.01 && frame.hesitation_frac >= 1.0 {
            let pulse = 0.65 + 0.35 * (frame.time_s * 12.0).sin().abs();
            let badge_c = pos2(target.x, target.y - r - 15.0);
            let col = alpha(amber, hes_a * pulse);
            let pts = vec![
                pos2(badge_c.x, badge_c.y - 7.5),
                pos2(badge_c.x + 7.5, badge_c.y),
                pos2(badge_c.x, badge_c.y + 7.5),
                pos2(badge_c.x - 7.5, badge_c.y),
            ];
            painter.add(egui::Shape::convex_polygon(
                pts,
                alpha(amber, hes_a * 0.25 * pulse),
                Stroke::new(1.6, col),
            ));
            painter.text(
                badge_c,
                Align2::CENTER_CENTER,
                "!",
                fonts::bold(10.5),
                col,
            );
        }
    }

    // 7. Transient overshoot / undershoot / perfect directional markers
    let ov_a = cfg.cue_alpha(cfg.overshoot_marker);
    if ov_a > 0.01 {
        for cue in &frame.cues {
            let fade = (1.0 - cue.age_frac).clamp(0.0, 1.0);
            if fade <= 0.02 {
                continue;
            }
            let dir = if cue.dir.length_sq() > 1e-4 {
                cue.dir.normalized()
            } else {
                vec2(1.0, 0.0)
            };
            let perp = vec2(-dir.y, dir.x);
            let (col, side, label) = match cue.outcome {
                FlickOutcome::Overshoot => (pal.negative, 1.0, "OVER"),
                FlickOutcome::Undershoot => (amber, -1.0, "SHORT"),
                FlickOutcome::Perfect => (pal.positive, 0.0, "CLEAN"),
            };
            let c = alpha(col, ov_a * fade);
            if side != 0.0 {
                let tip = cue.pos + dir * (side * (16.0 + cue.age_frac * 8.0));
                let back = tip - dir * (side * 6.5);
                painter.line_segment([tip, back + perp * 5.0], Stroke::new(2.0, c));
                painter.line_segment([tip, back - perp * 5.0], Stroke::new(2.0, c));
                painter.text(
                    tip + vec2(0.0, -10.0),
                    Align2::CENTER_BOTTOM,
                    label,
                    fonts::bold(9.5),
                    c,
                );
            } else if cue.hit {
                painter.circle_stroke(
                    cue.pos,
                    12.0 + cue.age_frac * 10.0,
                    Stroke::new(1.6, c),
                );
            }
        }
    }
}

fn alpha(col: Color32, a: f32) -> Color32 {
    theme::with_alpha(col, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

fn paint_dashed_line(
    painter: &egui::Painter,
    from: Pos2,
    to: Pos2,
    dash: f32,
    gap: f32,
    stroke: Stroke,
) {
    let delta = to - from;
    let total = delta.length();
    if total < 1.0 {
        return;
    }
    let dir = delta / total;
    let step = (dash + gap).max(2.0);
    let mut d = 0.0f32;
    while d < total {
        let end = (d + dash).min(total);
        painter.line_segment([from + dir * d, from + dir * end], stroke);
        d += step;
    }
}

fn paint_dashed_circle(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    segments: usize,
    stroke: Stroke,
) {
    let segs = segments.max(6);
    let step = std::f32::consts::TAU / segs as f32;
    for i in 0..segs {
        let a0 = i as f32 * step;
        let a1 = a0 + step * 0.55;
        let p0 = pos2(center.x + a0.cos() * radius, center.y + a0.sin() * radius);
        let p1 = pos2(center.x + a1.cos() * radius, center.y + a1.sin() * radius);
        painter.line_segment([p0, p1], stroke);
    }
}
