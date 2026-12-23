//! Interactive 2D trajectory replay canvas and per-flick stats inspector.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Pos2, RichText, Sense, Stroke,
    StrokeKind, pos2, vec2,
};

use crate::core::flick::{CompletedFlick, FlickOutcome, FlickSample};
use crate::core::ui::{fonts, theme};

/// Persistent playback state for the currently inspected flick on the Results screen.
#[derive(Clone, Debug)]
pub struct FlickReplayState {
    pub selected_idx: usize,
    pub playing: bool,
    pub progress: f32,
    pub speed: f32,
}

impl Default for FlickReplayState {
    fn default() -> Self { Self { selected_idx: 0, playing: true, progress: 0.0, speed: 0.5 } }
}

impl FlickReplayState {
    pub fn select(&mut self, idx: usize) { self.selected_idx = idx; self.progress = 0.0; self.playing = true; }
}

/// Renders the 2D angular trajectory replay canvas + playback bar + selected flick metrics.
pub fn render_flick_replay_card(
    ui: &mut egui::Ui,
    width: f32,
    flick: &CompletedFlick,
    state: &mut FlickReplayState,
    landing_zone_scale: f32,
) {
    let pal = theme::palette();
    let amber = theme::lerp_color(pal.highlight, pal.negative, 0.35);

    // Advance replay playback smoothly
    if state.playing {
        let dt = ui.ctx().input(|i| i.stable_dt).clamp(0.001, 0.05);
        let dur_s = (flick.flick_duration_ms * 0.001).max(0.22);
        state.progress += (dt * state.speed) / dur_s;
        if state.progress >= 1.0 {
            state.progress = 0.0;
        }
        ui.ctx().request_repaint();
    }

    egui::Frame::new()
        .fill(pal.surface)
        .corner_radius(CornerRadius::same(pal.radius_lg))
        .stroke(if pal.border_enabled { Stroke::new(1.0, pal.border) } else { Stroke::NONE })
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            let inner_w = (width - 32.0).max(260.0);
            ui.set_width(inner_w);
            let wide = inner_w >= 680.0;
            let gap = 16.0;
            let canvas_w = if wide { ((inner_w - gap) * 0.65).floor() } else { inner_w };
            let stats_w = if wide { (inner_w - gap - canvas_w).max(200.0) } else { inner_w };
            if wide {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    ui.vertical(|ui| {
                        ui.set_width(canvas_w);
                        paint_trajectory_canvas(ui, canvas_w, 224.0, flick, state.progress, landing_zone_scale, amber);
                        ui.add_space(10.0);
                        render_playback_controls(ui, canvas_w, flick, state);
                    });
                    ui.vertical(|ui| { ui.set_width(stats_w); render_selected_stats(ui, stats_w, flick, amber); });
                });
            } else {
                paint_trajectory_canvas(ui, canvas_w, 204.0, flick, state.progress, landing_zone_scale, amber);
                ui.add_space(10.0);
                render_playback_controls(ui, canvas_w, flick, state);
                ui.add_space(12.0);
                render_selected_stats(ui, stats_w, flick, amber);
            }
        });
}

fn paint_trajectory_canvas(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    flick: &CompletedFlick,
    progress: f32,
    landing_zone_scale: f32,
    amber: Color32,
) {
    let pal = theme::palette();
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
    let p = ui.painter().with_clip_rect(rect);
    let cr = CornerRadius::same(pal.radius_md);
    p.rect_filled(rect, cr, pal.recess_bg);

    // Coordinate transform: origin (along_norm=1, perp=0) -> left; target (0,0) -> right
    let origin_x = rect.left() + rect.width() * 0.14;
    let target_x = rect.left() + rect.width() * 0.78;
    let center_y = rect.center().y;
    let span_x = (target_x - origin_x).max(40.0);
    let start_dist = flick.start_dist_deg.max(1.0);
    let px_per_deg_x = span_x / start_dist;
    let max_perp = flick.max_deviation_deg.max(flick.target_radius_deg * 2.2).max(2.5);
    let px_per_deg_y = px_per_deg_x.min((rect.height() * 0.40) / max_perp);

    let to_screen = |along_norm: f32, perp_deg: f32| -> Pos2 {
        let x = target_x - along_norm * span_x;
        let y = center_y - perp_deg * px_per_deg_y;
        pos2(x, y)
    };

    let origin_pt = to_screen(1.0, 0.0);
    let target_pt = to_screen(0.0, 0.0);

    // Subtle reference axes
    let axis_col = theme::with_alpha(pal.grid, 110);
    p.line_segment([pos2(rect.left() + 8.0, center_y), pos2(rect.right() - 8.0, center_y)], Stroke::new(1.0, axis_col));
    p.line_segment([pos2(target_x, rect.top() + 8.0), pos2(target_x, rect.bottom() - 8.0)], Stroke::new(1.0, axis_col));

    // Target hitbox circle + Landing zone ring
    let tgt_r = (flick.target_radius_deg * px_per_deg_y).clamp(9.0, 38.0);
    let lz_r = (tgt_r * landing_zone_scale).clamp(tgt_r + 5.0, rect.height() * 0.44);
    p.circle_stroke(target_pt, lz_r, Stroke::new(1.2, theme::with_alpha(pal.accent, 95)));
    p.circle_filled(target_pt, tgt_r, theme::with_alpha(pal.accent, 32));
    p.circle_stroke(target_pt, tgt_r, Stroke::new(1.6, theme::with_alpha(pal.accent, 190)));

    // Dashed ideal straight line from origin to target
    let dash_steps = 16;
    for i in 0..dash_steps {
        if i % 2 == 0 {
            let a = i as f32 / dash_steps as f32;
            let b = ((i + 1) as f32 / dash_steps as f32).min(1.0);
            p.line_segment(
                [origin_pt.lerp(target_pt, a), origin_pt.lerp(target_pt, b)],
                Stroke::new(1.3, theme::with_alpha(pal.text_weak, 110)),
            );
        }
    }
    p.circle_filled(origin_pt, 3.5, pal.text_weak);

    // Recorded path polyline colored by deviation / overshoot
    if flick.samples.len() >= 2 {
        let mut min_along = f32::INFINITY;
        let mut apex_pt = None;
        for pair in flick.samples.windows(2) {
            let (s0, s1) = (pair[0], pair[1]);
            let p0 = to_screen(s0.along_norm, s0.perp_deg);
            let p1 = to_screen(s1.along_norm, s1.perp_deg);
            let col = if s1.along_norm < -0.02 {
                pal.negative
            } else {
                let t = ((s1.perp_deg.abs() - 0.8) / 2.2).clamp(0.0, 1.0);
                theme::lerp_color(pal.positive, amber, t)
            };
            p.line_segment([p0, p1], Stroke::new(2.2, col));
            if s1.along_norm < min_along {
                min_along = s1.along_norm;
                apex_pt = Some(p1);
            }
        }

        // Overshoot apex marker
        if flick.overshoot_deg > 0.25
            && let Some(apex) = apex_pt
        {
            p.circle_stroke(apex, 5.0, Stroke::new(1.6, pal.negative));
            p.text(
                apex + vec2(0.0, -9.0),
                Align2::CENTER_BOTTOM,
                format!("+{:.1}°", flick.overshoot_deg),
                fonts::mono(9.5),
                pal.negative,
            );
        }

        // Shot endpoint marker
        if let Some(last) = flick.samples.last() {
            let end_pt = to_screen(last.along_norm, last.perp_deg);
            let end_col = if flick.hit { pal.positive } else { pal.negative };
            if flick.hit {
                p.circle_filled(end_pt, 4.0, end_col);
            } else {
                p.line_segment([end_pt - vec2(4.0, 4.0), end_pt + vec2(4.0, 4.0)], Stroke::new(2.0, end_col));
                p.line_segment([end_pt + vec2(-4.0, 4.0), end_pt + vec2(4.0, -4.0)], Stroke::new(2.0, end_col));
            }
        }

        // Animated playback crosshair dot
        let sample = sample_at_progress(&flick.samples, progress);
        let cur_pt = to_screen(sample.along_norm, sample.perp_deg);
        p.circle_filled(cur_pt, 5.5, theme::with_alpha(pal.text, 55));
        p.circle_filled(cur_pt, 3.2, pal.text);
        p.circle_stroke(cur_pt, 6.5, Stroke::new(1.4, pal.accent));
    }

    // Legend labels
    p.text(pos2(rect.left() + 10.0, rect.top() + 8.0), Align2::LEFT_TOP, "START", fonts::bold(9.5), pal.text_subtle);
    p.text(pos2(target_x, rect.top() + 8.0), Align2::CENTER_TOP, "TARGET", fonts::bold(9.5), pal.accent);
    p.text(pos2(rect.right() - 10.0, rect.top() + 8.0), Align2::RIGHT_TOP, "OVERSHOOT", fonts::bold(9.5), pal.negative);

    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }
}

fn sample_at_progress(samples: &[FlickSample], progress: f32) -> FlickSample {
    if samples.len() <= 1 {
        return samples.first().copied().unwrap_or_default();
    }
    let pos = progress.clamp(0.0, 1.0) * (samples.len() - 1) as f32;
    let i0 = (pos.floor() as usize).min(samples.len() - 1);
    let i1 = (i0 + 1).min(samples.len() - 1);
    let t = pos - i0 as f32;
    let (a, b) = (samples[i0], samples[i1]);
    FlickSample {
        t_ms: a.t_ms + (b.t_ms - a.t_ms) * t,
        err_deg: a.err_deg.lerp(b.err_deg, t),
        along_norm: a.along_norm + (b.along_norm - a.along_norm) * t,
        perp_deg: a.perp_deg + (b.perp_deg - a.perp_deg) * t,
        speed_deg_s: a.speed_deg_s + (b.speed_deg_s - a.speed_deg_s) * t,
        on_target: a.on_target || b.on_target,
    }
}

fn render_playback_controls(
    ui: &mut egui::Ui,
    width: f32,
    flick: &CompletedFlick,
    state: &mut FlickReplayState,
) {
    let pal = theme::palette();
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.x = 6.0;
        let play_label = if state.playing { "Pause" } else { "Play" };
        if theme::pill_action(ui, None, play_label, theme::ButtonTone::Primary, 26.0).clicked() {
            state.playing = !state.playing;
        }
        for (spd, lbl) in [(0.25f32, "0.25x"), (0.5, "0.5x"), (1.0, "1x")] {
            let tone = if (state.speed - spd).abs() < 0.05 { theme::ButtonTone::Primary } else { theme::ButtonTone::Secondary };
            if theme::pill_action(ui, None, lbl, tone, 26.0).clicked() { state.speed = spd; }
        }
        ui.spacing_mut().slider_width = (ui.available_width() - 78.0).max(60.0);
        if ui.add(egui::Slider::new(&mut state.progress, 0.0..=1.0).show_value(false)).dragged() {
            state.playing = false;
        }
        let cur_ms = state.progress * flick.flick_duration_ms;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(format!("{cur_ms:.0}/{:.0}ms", flick.flick_duration_ms)).font(fonts::mono(11.0)).color(pal.text_weak));
        });
    });
}

fn render_selected_stats(ui: &mut egui::Ui, width: f32, flick: &CompletedFlick, amber: Color32) {
    let pal = theme::palette();
    let out_col = match flick.outcome {
        FlickOutcome::Perfect => pal.positive,
        FlickOutcome::Overshoot => pal.negative,
        FlickOutcome::Undershoot => amber,
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(format!("FLICK #{} @ {:.1}s", flick.index, flick.round_time_s)).font(fonts::bold(13.0)).color(pal.text));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (hit_lbl, hit_col) = if flick.hit { ("HIT", pal.positive) } else { ("MISS", pal.negative) };
            ui.label(RichText::new(hit_lbl).font(fonts::bold(11.5)).color(hit_col));
            ui.label(RichText::new("·").color(pal.text_subtle));
            ui.label(RichText::new(flick.outcome.label()).font(fonts::bold(11.5)).color(out_col));
        });
    });
    ui.add_space(8.0);
    for (label, value) in [
        ("Flick Duration", format!("{:.0} ms", flick.flick_duration_ms)),
        ("Peak Velocity", format!("{:.0} °/s", flick.peak_speed_deg_s)),
        ("Max Deviation", format!("{:.2}°", flick.max_deviation_deg)),
        ("Overshoot", format!("{:.2}°", flick.overshoot_deg)),
        ("Undershoot", format!("{:.2}°", flick.undershoot_deg)),
        ("Corrections", format!("{}", flick.correction_count)),
        ("Hesitation", format!("{:.0} ms", flick.hesitation_ms)),
        ("Start Distance", format!("{:.1}°", flick.start_dist_deg)),
    ] {
        ui.horizontal(|ui| {
            ui.set_width(width);
            ui.label(RichText::new(label).font(fonts::regular(12.0)).color(pal.text_weak));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(value).font(fonts::mono(12.0)).color(pal.text));
            });
        });
        ui.add_space(4.0);
    }
}
