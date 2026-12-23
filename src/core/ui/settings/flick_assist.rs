//! Panorama Settings controls for the Flick Assist tab.

use bevy_egui::egui::{
    self, Align, CornerRadius, Layout, RichText, Sense, Stroke, StrokeKind, vec2,
};

use crate::core::flick::{FlickAssistCfg, FlickAssistPreset, FlickCueCfg};
use crate::core::ui::{fonts, theme};

use super::panorama::{
    panorama_slider_f32_row, panorama_slider_u32_row, panorama_toggle_row, sleek_slider_rail,
};

/// Master enable toggle + Global Opacity slider.
pub fn render_master_controls(
    ui: &mut egui::Ui,
    draft: &mut FlickAssistCfg,
    committed: &FlickAssistCfg,
) {
    panorama_toggle_row(
        ui,
        "flick_assist_enabled",
        "Enable Flick Assist Overlay",
        Some("Real-time coaching cues in Click tasks (off by default)"),
        &mut draft.enabled,
        committed.enabled,
        "ENABLED",
        "DISABLED",
    );

    let mut pct = (draft.global_opacity * 100.0).round() as u32;
    let base_pct = (committed.global_opacity * 100.0).round() as u32;
    panorama_slider_u32_row(
        ui,
        "flick_assist_global_opacity",
        "Global Overlay Opacity",
        Some("Master transparency multiplier for all cues"),
        &mut pct,
        base_pct,
        10..=100,
        "%",
        None,
    );
    draft.global_opacity = (pct as f32 * 0.01).clamp(0.10, 1.0);
}

/// One-click preset pills (`Beginner`, `Path Focus`, `Stop & Micro`, `Timing`, `Full`, `Reset`).
pub fn render_preset_pills(ui: &mut egui::Ui, draft: &mut FlickAssistCfg) {
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for preset in FlickAssistPreset::ALL {
            if theme::pill_action(ui, None, preset.label(), theme::ButtonTone::Secondary, 30.0)
                .clicked()
            {
                draft.apply_preset(preset);
            }
        }
        if theme::pill_action(ui, None, "Reset Cues", theme::ButtonTone::Secondary, 30.0).clicked() {
            let keep_enabled = draft.enabled;
            *draft = FlickAssistCfg {
                enabled: keep_enabled,
                ..FlickAssistCfg::default()
            };
        }
    });
    ui.add_space(6.0);
}

/// 2-column grid of all 10 independent Flick Assist cues with inline opacity sliders.
pub fn render_visuals_grid(
    ui: &mut egui::Ui,
    draft: &mut FlickAssistCfg,
    committed: &FlickAssistCfg,
) {
    let entries: [(&str, &str, &str, &mut FlickCueCfg, FlickCueCfg); 10] = [
        ("cue_path_line", "Optimal Path Line", "Straight dashed guide from flick origin to active target", &mut draft.path_line, committed.path_line),
        ("cue_live_trail", "Live Crosshair Trail", "Fading motion ribbon revealing curvature and stutter", &mut draft.live_trail, committed.live_trail),
        ("cue_deviation", "Path Deviation Cue", "Color shift and perpendicular error tick when drifting off-line", &mut draft.deviation_cue, committed.deviation_cue),
        ("cue_landing_zone", "Landing Zone Ring", "Outer circle around target marking ideal initial-flick landing area", &mut draft.landing_zone_ring, committed.landing_zone_ring),
        ("cue_micro_halo", "Micro-Correction Halo", "Inner halo pulsing when shifting from gross flick to micro-adjust", &mut draft.micro_correct_halo, committed.micro_correct_halo),
        ("cue_speed_gauge", "Flick Speed Gauge", "Compact velocity bar flagging slow dragging vs. crisp flicks", &mut draft.speed_gauge, committed.speed_gauge),
        ("cue_overshoot", "Overshoot / Short Marker", "Directional chevron after shots signaling overshoot or undershoot", &mut draft.overshoot_marker, committed.overshoot_marker),
        ("cue_shot_timing", "Shot Timing Ring", "Target-lock highlight ring when crosshair enters the hitbox", &mut draft.shot_timing_ring, committed.shot_timing_ring),
        ("cue_hesitation", "Hesitation Alert", "Warning badge above target when lingering past threshold", &mut draft.hesitation_icon, committed.hesitation_icon),
        ("cue_next_chain", "Next Target Chain", "Subtle connector line toward the nearest secondary target", &mut draft.next_target_chain, committed.next_target_chain),
    ];

    ui.add_space(6.0);
    let avail_w = ui.available_width();
    let two_col = avail_w >= 560.0;
    let gap = 10.0;
    let card_w = if two_col {
        ((avail_w - gap) * 0.5).floor()
    } else {
        avail_w
    };

    let mut iter = entries.into_iter();
    while let Some(left) = iter.next() {
        if two_col {
            let right = iter.next();
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                render_cue_card(ui, card_w, left.0, left.1, left.2, left.3, left.4);
                if let Some(r) = right {
                    render_cue_card(ui, card_w, r.0, r.1, r.2, r.3, r.4);
                }
            });
        } else {
            render_cue_card(ui, card_w, left.0, left.1, left.2, left.3, left.4);
        }
        ui.add_space(8.0);
    }
}

fn render_cue_card(
    ui: &mut egui::Ui,
    width: f32,
    id: &str,
    title: &str,
    desc: &str,
    cue: &mut FlickCueCfg,
    committed: FlickCueCfg,
) {
    let pal = theme::palette();
    let modified = *cue != committed;
    let cr = CornerRadius::same(pal.radius_sm);
    let inner_w = (width - 24.0).max(160.0);

    ui.allocate_ui_with_layout(
        vec2(width, 0.0),
        Layout::top_down(Align::Min),
        |ui| {
            ui.set_min_width(width);
            ui.set_max_width(width);
            egui::Frame::new()
                .fill(pal.surface_2)
                .corner_radius(cr)
                .stroke(if pal.border_enabled {
                    Stroke::new(
                        1.0,
                        if modified { theme::with_alpha(pal.accent, 140) } else { pal.border },
                    )
                } else {
                    Stroke::NONE
                })
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_min_width(inner_w);
                    ui.set_max_width(inner_w);
                    ui.spacing_mut().item_spacing.y = 4.0;

                    // Row 1: Title + ON/OFF toggle pill
                    ui.allocate_ui_with_layout(
                        vec2(inner_w, 22.0),
                        Layout::left_to_right(Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(
                                    RichText::new(title).font(fonts::bold(12.5)).color(pal.text),
                                )
                                .truncate(),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let label = if cue.enabled { "ON" } else { "OFF" };
                                let (r, resp) = ui.allocate_exact_size(vec2(44.0, 22.0), Sense::click());
                                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                if resp.clicked() {
                                    cue.enabled = !cue.enabled;
                                }
                                let fill = if cue.enabled { theme::with_alpha(pal.accent, 42) } else { pal.surface };
                                let stroke_col = if cue.enabled { pal.accent } else { pal.border };
                                let text_col = if cue.enabled { pal.accent } else { pal.text_subtle };
                                let p = ui.painter();
                                p.rect_filled(r, CornerRadius::same(11), fill);
                                p.rect_stroke(r, CornerRadius::same(11), Stroke::new(1.0, stroke_col), StrokeKind::Inside);
                                p.text(r.center(), egui::Align2::CENTER_CENTER, label, fonts::bold(10.0), text_col);
                            });
                        },
                    );

                    // Row 2: Wrapped description with consistent minimum height
                    ui.allocate_ui_with_layout(
                        vec2(inner_w, 28.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            ui.set_min_height(28.0);
                            ui.add(
                                egui::Label::new(
                                    RichText::new(desc).font(fonts::regular(11.0)).color(pal.text_weak),
                                )
                                .wrap(),
                            );
                        },
                    );

                    // Row 3: Sleek Panorama opacity rail + percentage readout
                    ui.add_enabled_ui(cue.enabled, |ui| {
                        ui.allocate_ui_with_layout(
                            vec2(inner_w, 24.0),
                            Layout::left_to_right(Align::Center),
                            |ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                ui.label(
                                    RichText::new("Opacity")
                                        .font(fonts::medium(11.0))
                                        .color(pal.text_subtle),
                                );
                                let pct = (cue.opacity * 100.0).round() as u32;
                                let rail_w = (inner_w - 92.0).max(60.0);
                                let norm = ((cue.opacity - 0.10) / 0.90).clamp(0.0, 1.0);
                                if let Some(t) = sleek_slider_rail(ui, egui::Id::new(("flick_cue_op", id)), rail_w, norm) {
                                    cue.opacity = (0.10 + t * 0.90).clamp(0.10, 1.0);
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{pct}%"))
                                            .font(fonts::mono(11.0))
                                            .color(pal.text_weak),
                                    );
                                });
                            },
                        );
                    });
                });
        },
    );
}

/// Tuning sliders (`Hesitation Threshold ms`, `Landing Zone Scale`).
pub fn render_tuning_controls(
    ui: &mut egui::Ui,
    draft: &mut FlickAssistCfg,
    committed: &FlickAssistCfg,
) {
    let mut hes = draft.hesitation_threshold_ms.round() as u32;
    let base_hes = committed.hesitation_threshold_ms.round() as u32;
    panorama_slider_u32_row(
        ui,
        "flick_hesitation_ms",
        "Hesitation Threshold",
        Some("On-target dwell before alert pulses"),
        &mut hes,
        base_hes,
        50..=400,
        " ms",
        None,
    );
    draft.hesitation_threshold_ms = (hes as f32).clamp(50.0, 400.0);

    let mut scale = draft.landing_zone_scale;
    panorama_slider_f32_row(
        ui,
        "flick_landing_scale",
        "Landing Zone Scale",
        Some("Multiplier of target angular radius"),
        &mut scale,
        committed.landing_zone_scale,
        1.2..=3.0,
        1,
        "x",
    );
    draft.landing_zone_scale = scale.clamp(1.2, 3.0);
}
