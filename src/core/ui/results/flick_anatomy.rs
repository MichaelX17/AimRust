//! Post-run Flick Anatomy tab: KPI header, diagnosis banner, interactive timeline,
//! and Overview summary strip.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, RichText, Sense, Stroke, StrokeKind,
    pos2, vec2,
};

use crate::core::flick::{FlickOutcome, FlickSessionData};
use crate::core::ui::{fonts, theme};

use super::flick_replay_card::{FlickReplayState, render_flick_replay_card};
use super::layout::SECTION_GAP;

/// Compact 1-line summary strip shown on the Results Overview tab for Click tasks.
/// Returns `true` if the user clicked `Inspect Flicks`.
pub fn render_overview_summary_strip(
    ui: &mut egui::Ui,
    width: f32,
    session: &FlickSessionData,
) -> bool {
    let total = session.flicks.len();
    if total == 0 {
        return false;
    }
    let pal = theme::palette();
    let mut inspect_clicked = false;
    let pct = |n: u32| ((n as f32 / total as f32) * 100.0).round() as u32;
    let summary = format!(
        "{}% Perfect · {}% Over · {}% Under · {:.0} ms avg ({} flicks)",
        pct(session.perfect_count),
        pct(session.overshoot_count),
        pct(session.undershoot_count),
        session.avg_flick_ms,
        total,
    );

    egui::Frame::new()
        .fill(pal.surface)
        .corner_radius(CornerRadius::same(pal.radius_md))
        .stroke(if pal.border_enabled { Stroke::new(1.0, pal.border) } else { Stroke::NONE })
        .inner_margin(egui::Margin::symmetric(16, 10))
        .show(ui, |ui| {
            ui.set_width((width - 32.0).max(200.0));
            ui.horizontal(|ui| {
                ui.label(RichText::new("FLICK ANATOMY").font(fonts::bold(11.5)).color(pal.accent));
                ui.add_space(10.0);
                ui.label(RichText::new(summary).font(fonts::medium(12.5)).color(pal.text_weak));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::pill_action(ui, None, "Inspect Flicks ->", theme::ButtonTone::Secondary, 28.0).clicked() {
                        inspect_clicked = true;
                    }
                });
            });
        });

    inspect_clicked
}

/// Renders the full Flick Anatomy view (KPI header + timeline + 2D trajectory replay).
pub fn render_flick_anatomy_tab(
    ui: &mut egui::Ui,
    width: f32,
    session: &FlickSessionData,
    replay: &mut FlickReplayState,
    interactive: bool,
    landing_zone_scale: f32,
) {
    let count = session.flicks.len();
    if count == 0 {
        return;
    }
    if replay.selected_idx >= count {
        replay.selected_idx = 0;
    }

    // Keyboard Left / Right flick stepping after input lockout
    if interactive {
        if ui.ctx().input(|i| i.key_pressed(egui::Key::ArrowLeft)) && replay.selected_idx > 0 {
            replay.select(replay.selected_idx - 1);
        }
        if ui.ctx().input(|i| i.key_pressed(egui::Key::ArrowRight)) && replay.selected_idx + 1 < count {
            replay.select(replay.selected_idx + 1);
        }
    }

    render_kpi_and_diagnosis(ui, width, session);
    ui.add_space(SECTION_GAP);
    render_flick_timeline(ui, width, session, replay);
    ui.add_space(SECTION_GAP);
    render_flick_replay_card(ui, width, &session.flicks[replay.selected_idx], replay, landing_zone_scale);
}

fn render_kpi_and_diagnosis(ui: &mut egui::Ui, width: f32, session: &FlickSessionData) {
    let pal = theme::palette();
    let amber = theme::lerp_color(pal.highlight, pal.negative, 0.35);
    let total = session.flicks.len().max(1) as f32;
    let perf_f = session.perfect_count as f32 / total;
    let over_f = session.overshoot_count as f32 / total;
    let under_f = session.undershoot_count as f32 / total;

    egui::Frame::new()
        .fill(pal.surface)
        .corner_radius(CornerRadius::same(pal.radius_lg))
        .stroke(if pal.border_enabled { Stroke::new(1.0, pal.border) } else { Stroke::NONE })
        .inner_margin(egui::Margin::same(16))
        .show(ui, |ui| {
            let inner_w = (width - 32.0).max(240.0);
            ui.set_width(inner_w);
            ui.horizontal(|ui| {
                ui.label(RichText::new("OUTCOME BREAKDOWN").font(fonts::bold(11.5)).color(pal.text_subtle));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(format!("Under {} ({:.0}%)", session.undershoot_count, under_f * 100.0)).font(fonts::medium(11.5)).color(amber));
                    ui.label(RichText::new("·").color(pal.text_subtle));
                    ui.label(RichText::new(format!("Over {} ({:.0}%)", session.overshoot_count, over_f * 100.0)).font(fonts::medium(11.5)).color(pal.negative));
                    ui.label(RichText::new("·").color(pal.text_subtle));
                    ui.label(RichText::new(format!("Perfect {} ({:.0}%)", session.perfect_count, perf_f * 100.0)).font(fonts::medium(11.5)).color(pal.positive));
                });
            });
            ui.add_space(6.0);

            let (bar_rect, _) = ui.allocate_exact_size(vec2(inner_w, 10.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(bar_rect, CornerRadius::same(5), pal.surface_2);
            let mut x = bar_rect.left();
            for (frac, col) in [(perf_f, pal.positive), (over_f, pal.negative), (under_f, amber)] {
                let w = bar_rect.width() * frac;
                if w > 1.0 {
                    let seg = egui::Rect::from_min_size(pos2(x, bar_rect.top()), vec2(w, bar_rect.height()));
                    p.rect_filled(seg, CornerRadius::same(3), col);
                    x += w;
                }
            }

            ui.add_space(12.0);

            // 4 KPI tiles
            let gap = 10.0;
            let tile_w = ((inner_w - gap * 3.0) / 4.0).max(80.0);
            let tiles = [
                ("AVG FLICK SPEED", format!("{:.0} ms", session.avg_flick_ms)),
                ("AVG HESITATION", format!("{:.0} ms", session.avg_hesitation_ms)),
                ("AVG DEVIATION", format!("{:.2}°", session.avg_deviation_deg)),
                ("AVG CORRECTIONS", format!("{:.2}", session.avg_corrections)),
            ];
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for (label, val) in tiles {
                    egui::Frame::new()
                        .fill(pal.surface_2)
                        .corner_radius(CornerRadius::same(pal.radius_sm))
                        .inner_margin(egui::Margin::symmetric(12, 8))
                        .show(ui, |ui| {
                            ui.set_width((tile_w - 24.0).max(60.0));
                            ui.label(RichText::new(label).font(fonts::bold(9.5)).color(pal.text_subtle));
                            ui.add_space(2.0);
                            ui.label(RichText::new(val).font(fonts::mono(16.0)).color(pal.text));
                        });
                }
            });

            ui.add_space(10.0);

            // Actionable coaching diagnosis pill
            egui::Frame::new()
                .fill(theme::with_alpha(pal.accent, 22))
                .corner_radius(CornerRadius::same(pal.radius_sm))
                .stroke(Stroke::new(1.0, theme::with_alpha(pal.accent, 80)))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.set_width((inner_w - 24.0).max(160.0));
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(session.diagnosis.headline())
                                .font(fonts::bold(12.5))
                                .color(pal.text),
                        );
                        ui.label(RichText::new("—").color(pal.text_subtle));
                        ui.label(
                            RichText::new(session.diagnosis.suggestion())
                                .font(fonts::regular(12.0))
                                .color(pal.text_weak),
                        );
                    });
                });
        });
}

fn render_flick_timeline(
    ui: &mut egui::Ui,
    width: f32,
    session: &FlickSessionData,
    replay: &mut FlickReplayState,
) {
    let pal = theme::palette();
    let amber = theme::lerp_color(pal.highlight, pal.negative, 0.35);
    let count = session.flicks.len();

    egui::Frame::new()
        .fill(pal.surface)
        .corner_radius(CornerRadius::same(pal.radius_lg))
        .stroke(if pal.border_enabled {
            Stroke::new(1.0, pal.border)
        } else {
            Stroke::NONE
        })
        .inner_margin(egui::Margin::symmetric(16, 12))
        .show(ui, |ui| {
            let inner_w = (width - 32.0).max(240.0);
            ui.set_width(inner_w);

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("FLICK TIMELINE ({} OF {})", replay.selected_idx + 1, count))
                        .font(fonts::bold(11.5))
                        .color(pal.text_subtle),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if theme::pill_action(ui, None, "Next ->", theme::ButtonTone::Secondary, 24.0).clicked()
                        && replay.selected_idx + 1 < count
                    {
                        replay.select(replay.selected_idx + 1);
                    }
                    if theme::pill_action(ui, None, "<- Prev", theme::ButtonTone::Secondary, 24.0).clicked()
                        && replay.selected_idx > 0
                    {
                        replay.select(replay.selected_idx - 1);
                    }
                });
            });
            ui.add_space(8.0);

            egui::ScrollArea::horizontal()
                .id_salt("flick_anatomy_timeline_scroll")
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        for (idx, flick) in session.flicks.iter().enumerate() {
                            let selected = idx == replay.selected_idx;
                            let base_col = match flick.outcome {
                                FlickOutcome::Perfect => pal.positive,
                                FlickOutcome::Overshoot => pal.negative,
                                FlickOutcome::Undershoot => amber,
                            };
                            let (r, resp) = ui.allocate_exact_size(vec2(30.0, 28.0), Sense::click());
                            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                            if resp.clicked() {
                                replay.select(idx);
                            }
                            let fill = if selected {
                                base_col
                            } else {
                                theme::with_alpha(base_col, 48)
                            };
                            let text_col = if selected { pal.on_accent } else { pal.text };
                            let p = ui.painter();
                            p.rect_filled(r, CornerRadius::same(5), fill);
                            if selected {
                                p.rect_stroke(r, CornerRadius::same(5), Stroke::new(1.5, pal.text), StrokeKind::Inside);
                            }
                            p.text(
                                r.center(),
                                Align2::CENTER_CENTER,
                                format!("{}", flick.index),
                                fonts::mono(11.0),
                                text_col,
                            );
                            if !flick.hit {
                                p.circle_filled(
                                    pos2(r.right() - 4.5, r.top() + 4.5),
                                    2.5,
                                    Color32::WHITE,
                                );
                            }
                        }
                    });
                });
        });
}
