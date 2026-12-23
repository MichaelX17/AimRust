//! Stylized CS:GO Panorama-inspired setting row primitives:
//! airy hover-lit horizontal rows, hairline separators, sleek thin-rail sliders
//! with bordered monospace readouts, uppercase dropdown selectors, and crisp state toggles.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, pos2, vec2,
};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme};

use super::components;
use super::sliders;
use super::state::SettingsUiState;

pub const PANORAMA_ROW_H: f32 = 44.0;
const CONTROL_GAP: f32 = 12.0;

/// Renders a clean section heading inside the settings column.
pub fn section_heading(ui: &mut egui::Ui, title: &str, first: bool) {
    if !first {
        ui.add_space(22.0);
    } else {
        ui.add_space(6.0);
    }

    let pal = theme::palette();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());

    let p = ui.painter();
    let pip = Rect::from_center_size(pos2(rect.left() + 2.0, rect.center().y), vec2(3.0, 14.0));
    p.rect_filled(pip, CornerRadius::same(2), pal.accent);
    p.text(
        pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        title,
        fonts::bold(14.0),
        pal.text,
    );

    ui.add_space(6.0);
}

/// Core horizontal setting row: full-row hover tint, crisp bottom hairline,
/// left-aligned label (+ optional muted hint), and right-aligned control slot.
pub fn panorama_row(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    hint: Option<&str>,
    modified: bool,
    right_control: impl FnOnce(&mut egui::Ui, bool),
) {
    let pal = theme::palette();
    let row_w = ui.available_width();
    let (rect, bg_resp) = ui.allocate_exact_size(vec2(row_w, PANORAMA_ROW_H), Sense::hover());

    let pointer_in = ui
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|pos| rect.contains(pos) && ui.is_enabled());
    let hover = ui
        .ctx()
        .animate_bool_responsive(Id::new(("settings_row_hover", id_salt)), pointer_in);

    let p = ui.painter();
    if hover > 0.01 {
        let hover_alpha = if pal.dark_mode { 95.0 } else { 110.0 };
        let wash = theme::with_alpha(pal.surface_hover, (hover * hover_alpha).round() as u8);
        p.rect_filled(rect, CornerRadius::same(pal.radius_sm.min(6)), wash);
    }

    // Subtle 1px bottom hairline divider (signature Panorama row rhythm)
    let line_alpha = if pal.dark_mode { 115 } else { 165 };
    p.line_segment(
        [
            pos2(rect.left() + 4.0, rect.bottom() - 0.5),
            pos2(rect.right() - 4.0, rect.bottom() - 0.5),
        ],
        Stroke::new(1.0, theme::with_alpha(pal.divider, line_alpha)),
    );

    // Optional subtle modified indicator dot on far left
    if modified {
        p.circle_filled(
            pos2(rect.left() + 5.0, rect.center().y),
            2.5,
            pal.accent,
        );
    }

    let inner_rect = rect.shrink2(vec2(12.0, 0.0));
    let mut row_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner_rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    row_ui.set_clip_rect(ui.clip_rect().intersect(rect));

    let label_col = if !row_ui.is_enabled() {
        pal.text_subtle
    } else {
        theme::lerp_color(pal.text_weak, pal.text, hover * 0.85)
    };

    let label_max_w = (inner_rect.width() * 0.50).max(110.0);
    row_ui.allocate_ui_with_layout(
        vec2(label_max_w, PANORAMA_ROW_H),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.add(
                egui::Label::new(
                    RichText::new(label)
                        .font(fonts::medium(13.5))
                        .color(label_col),
                )
                .truncate(),
            );
            if let Some(hint_text) = hint
                && inner_rect.width() >= 480.0
            {
                ui.add(
                    egui::Label::new(
                        RichText::new(hint_text)
                            .font(fonts::regular(11.0))
                            .color(pal.text_subtle),
                    )
                    .truncate(),
                );
            }
        },
    );

    row_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = CONTROL_GAP;
        right_control(ui, pointer_in);
    });

    let _ = bg_resp;
}

/// Sleek Panorama boolean row showing crisp uppercase state text (`ENABLED` / `DISABLED`)
/// paired with a smooth animated pill toggle switch.
#[allow(clippy::too_many_arguments)]
pub fn panorama_toggle_row(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    hint: Option<&str>,
    val: &mut bool,
    baseline_val: bool,
    on_label: &str,
    off_label: &str,
) {
    panorama_row(ui, id_salt, label, hint, *val != baseline_val, |ui, row_hovered| {
        let pal = theme::palette();
        let enabled = ui.is_enabled();

        let (switch_rect, switch_resp) =
            ui.allocate_exact_size(vec2(40.0, 22.0), Sense::click());
        let switch_resp = switch_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if switch_resp.clicked() && enabled {
            *val = !*val;
        }
        let active_col = if enabled {
            pal.accent
        } else {
            pal.accent.gamma_multiply(0.35)
        };
        theme::animated_toggle(ui, Id::new(("pan_toggle", id_salt)), *val, active_col, switch_rect);

        let state_text = if *val { on_label } else { off_label };
        let state_col = if !enabled {
            pal.text_subtle
        } else if *val {
            theme::lerp_color(pal.text, pal.accent_glow, if row_hovered { 0.35 } else { 0.15 })
        } else {
            theme::lerp_color(pal.text_subtle, pal.text_weak, if row_hovered { 0.7 } else { 0.0 })
        };
        let state_resp = ui
            .add(
                egui::Label::new(
                    RichText::new(state_text)
                        .font(fonts::bold(11.5))
                        .color(state_col),
                )
                .sense(Sense::click()),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if state_resp.clicked() && enabled {
            *val = !*val;
        }
    });
}

/// Sleek Panorama float slider row: thin illuminated rail + smooth thumb + compact value box.
#[allow(clippy::too_many_arguments)]
pub fn panorama_slider_f32_row(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    hint: Option<&str>,
    val: &mut f32,
    baseline_val: f32,
    range: std::ops::RangeInclusive<f32>,
    decimals: usize,
    suffix: &str,
) {
    let modified = (*val - baseline_val).abs() > 1e-3;
    panorama_row(ui, id_salt, label, hint, modified, |ui, _row_hovered| {
        let box_w = 68.0;
        // Right-to-left layout: value box goes first (flush right), then slider track
        ui.scope(|ui| {
            let min_step = if decimals >= 3 { 0.002 } else { 0.05 };
            let speed = ((*range.end() - *range.start()) / 200.0).max(min_step) as f64;
            sliders::numeric_input_f32_with_suffix(
                ui,
                val,
                range.clone(),
                speed,
                decimals,
                suffix,
                vec2(box_w, 26.0),
            );
        });

        let track_w = (ui.available_width() - 8.0).clamp(90.0, 210.0);
        let t_in = ((*val - *range.start()) / (*range.end() - *range.start()).max(1e-6))
            .clamp(0.0, 1.0);
        if let Some(t_out) = sleek_slider_rail(ui, Id::new(("pan_slider_f32", id_salt)), track_w, t_in) {
            let raw = *range.start() + t_out * (*range.end() - *range.start());
            let factor = 10_f32.powi(decimals as i32);
            *val = (raw * factor).round() / factor;
        }
    });
}

/// Sleek Panorama integer slider row with optional special label for `0` (e.g. `UNLIMITED`).
#[allow(clippy::too_many_arguments)]
pub fn panorama_slider_u32_row(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    hint: Option<&str>,
    val: &mut u32,
    baseline_val: u32,
    range: std::ops::RangeInclusive<u32>,
    suffix: &str,
    zero_label: Option<&str>,
) {
    let modified = *val != baseline_val;
    panorama_row(ui, id_salt, label, hint, modified, |ui, _row_hovered| {
        let box_w = if zero_label.is_some() { 82.0 } else { 68.0 };
        sliders::numeric_input_u32_with_suffix(
            ui,
            val,
            range.clone(),
            suffix,
            zero_label,
            vec2(box_w, 26.0),
        );

        let track_w = (ui.available_width() - 8.0).clamp(90.0, 210.0);
        let span = (*range.end() - *range.start()).max(1) as f32;
        let t_in = ((*val).saturating_sub(*range.start()) as f32 / span).clamp(0.0, 1.0);
        if let Some(t_out) = sleek_slider_rail(ui, Id::new(("pan_slider_u32", id_salt)), track_w, t_in) {
            let next = *range.start() + (t_out * span).round() as u32;
            *val = next.clamp(*range.start(), *range.end());
        }
    });
}

/// Bespoke CS:GO-style thin horizontal slider rail with smooth hover/drag thumb.
pub(super) fn sleek_slider_rail(ui: &mut egui::Ui, id: Id, width: f32, norm_val: f32) -> Option<f32> {
    let pal = theme::palette();
    let enabled = ui.is_enabled();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 26.0), Sense::click_and_drag());
    let resp = if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    };

    let pad = 7.0;
    let rail_left = rect.left() + pad;
    let rail_right = rect.right() - pad;
    let rail_w = (rail_right - rail_left).max(1.0);

    let mut updated = None;
    if enabled && (resp.dragged() || resp.clicked())
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let t = ((pos.x - rail_left) / rail_w).clamp(0.0, 1.0);
        updated = Some(t);
    }

    let t = updated.unwrap_or(norm_val).clamp(0.0, 1.0);
    let active = enabled && (resp.hovered() || resp.dragged());
    let active_t = ui.ctx().animate_bool_responsive(id, active);

    let cy = rect.center().y;
    let rail_h = 4.0;
    let track_rect = Rect::from_min_max(
        pos2(rail_left, cy - rail_h * 0.5),
        pos2(rail_right, cy + rail_h * 0.5),
    );
    let thumb_x = rail_left + rail_w * t;
    let fill_rect = Rect::from_min_max(
        pos2(rail_left, cy - rail_h * 0.5),
        pos2(thumb_x.max(rail_left + 2.0), cy + rail_h * 0.5),
    );

    let p = ui.painter();
    let unfilled_col = if pal.dark_mode {
        theme::with_alpha(pal.text_subtle, 85)
    } else {
        theme::with_alpha(pal.text_subtle, 70)
    };
    p.rect_filled(track_rect, CornerRadius::same(2), unfilled_col);

    let active_fill = if !enabled {
        pal.text_subtle
    } else {
        theme::lerp_color(pal.accent, pal.accent_glow, active_t * 0.45)
    };
    if t > 0.002 {
        p.rect_filled(fill_rect, CornerRadius::same(2), active_fill);
    }

    // Sleek thumb handle with subtle hover bloom
    let thumb_center = pos2(thumb_x, cy);
    let thumb_r = egui::lerp(5.5..=7.0, active_t);
    if active_t > 0.05 && enabled {
        p.circle_filled(
            thumb_center,
            thumb_r + 3.5,
            theme::with_alpha(pal.accent, (active_t * 50.0).round() as u8),
        );
    }
    let thumb_col = if !enabled {
        pal.text_subtle
    } else if pal.dark_mode {
        Color32::WHITE
    } else {
        pal.text
    };
    p.circle_filled(thumb_center, thumb_r, thumb_col);
    p.circle_stroke(
        thumb_center,
        thumb_r,
        Stroke::new(1.0, theme::with_alpha(pal.bg, 140)),
    );

    updated
}

/// Sleek Panorama uppercase dropdown selector (`FULLSCREEN ⌄`) with a floating
/// glass menu anchored cleanly beneath the trigger.
#[allow(clippy::too_many_arguments)]
pub fn panorama_dropdown_row<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    state: &mut SettingsUiState,
    id_salt: &str,
    label: &str,
    hint: Option<&str>,
    current: &mut T,
    baseline_val: T,
    options: &[(T, &str)],
) {
    let dropdown_id = Id::new(("pan_dropdown", id_salt));
    let is_open = state.open_dropdown == Some(dropdown_id);
    let current_text = options
        .iter()
        .find(|(v, _)| *v == *current)
        .map(|(_, s)| *s)
        .unwrap_or("-");

    let mut trigger_rect = Rect::NOTHING;

    panorama_row(ui, id_salt, label, hint, *current != baseline_val, |ui, row_hovered| {
        let pal = theme::palette();
        let display = current_text.to_uppercase();
        let font = fonts::bold(12.0);
        let galley = ui
            .painter()
            .layout_no_wrap(display, font, Color32::PLACEHOLDER);
        let desired_w = (galley.size().x + 34.0).max(118.0);
        let (rect, resp) = ui.allocate_exact_size(vec2(desired_w, 30.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        trigger_rect = rect;

        let hover = ui
            .ctx()
            .animate_bool_responsive(dropdown_id.with("trig_hover"), resp.hovered() || is_open);

        let p = ui.painter();
        let bg_alpha = if is_open {
            210
        } else if hover > 0.01 {
            (hover * 160.0).round() as u8
        } else if row_hovered {
            65
        } else {
            0
        };
        if bg_alpha > 0 {
            p.rect_filled(
                rect,
                CornerRadius::same(pal.radius_sm.min(6)),
                theme::with_alpha(pal.surface_2, bg_alpha),
            );
        }
        if is_open || hover > 0.05 {
            let stroke_col = if is_open {
                pal.accent
            } else {
                theme::with_alpha(pal.border_hover, (hover * 200.0).round() as u8)
            };
            p.rect_stroke(
                rect,
                CornerRadius::same(pal.radius_sm.min(6)),
                Stroke::new(1.0, stroke_col),
                StrokeKind::Inside,
            );
        }

        let fg = if is_open {
            pal.accent_glow
        } else {
            theme::lerp_color(pal.text, pal.accent_glow, hover * 0.25)
        };
        let chevron_x = rect.right() - 13.0;
        let text_x = (chevron_x - 10.0 - galley.size().x).max(rect.left() + 8.0);
        p.galley(pos2(text_x, rect.center().y - galley.size().y * 0.5), galley, fg);
        paint_chevron(p, pos2(chevron_x, rect.center().y), is_open, fg);

        if resp.clicked() {
            if is_open {
                state.open_dropdown = None;
            } else {
                state.open_dropdown = Some(dropdown_id);
                state.dropdown_opened_this_frame = true;
            }
        }
    });

    if state.open_dropdown == Some(dropdown_id) && trigger_rect.width() > 0.0 {
        let pal = theme::palette();
        let menu_w = trigger_rect.width().max(168.0);
        let screen = ui.ctx().content_rect();
        let menu_h_est = options.len() as f32 * 34.0 + 12.0;
        let open_up = trigger_rect.bottom() + menu_h_est + 12.0 > screen.bottom();
        let menu_pos = if open_up {
            pos2((trigger_rect.right() - menu_w).max(12.0), trigger_rect.top() - menu_h_est - 4.0)
        } else {
            pos2((trigger_rect.right() - menu_w).max(12.0), trigger_rect.bottom() + 4.0)
        };

        let area_resp = egui::Area::new(dropdown_id.with("popup"))
            .order(egui::Order::Foreground)
            .fixed_pos(menu_pos)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(pal.surface)
                    .stroke(Stroke::new(1.0, pal.border_hover))
                    .corner_radius(CornerRadius::same(pal.radius_md.min(10)))
                    .inner_margin(egui::Margin::same(5))
                    .shadow(egui::epaint::Shadow {
                        offset: [0, 8],
                        blur: 24,
                        spread: 0,
                        color: Color32::from_black_alpha(if pal.dark_mode { 160 } else { 55 }),
                    })
                    .show(ui, |ui| {
                        ui.set_width(menu_w - 10.0);
                        ui.spacing_mut().item_spacing.y = 2.0;
                        for (idx, &(opt_val, opt_label)) in options.iter().enumerate() {
                            let selected = *current == opt_val;
                            let (item_rect, item_resp) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 32.0),
                                Sense::click(),
                            );
                            let item_resp =
                                item_resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                            let h = ui.ctx().animate_bool_responsive(
                                dropdown_id.with(("opt", idx)),
                                item_resp.hovered(),
                            );

                            let ip = ui.painter();
                            let fill = if selected {
                                theme::with_alpha(pal.accent, if pal.dark_mode { 38 } else { 32 })
                            } else if h > 0.01 {
                                theme::with_alpha(pal.surface_hover, (h * 220.0).round() as u8)
                            } else {
                                Color32::TRANSPARENT
                            };
                            if fill.a() > 0 {
                                ip.rect_filled(
                                    item_rect,
                                    CornerRadius::same(pal.radius_sm.min(6)),
                                    fill,
                                );
                            }

                            let text_col = if selected {
                                pal.accent_glow
                            } else {
                                theme::lerp_color(pal.text_weak, pal.text, h)
                            };
                            ip.text(
                                pos2(item_rect.left() + 10.0, item_rect.center().y),
                                Align2::LEFT_CENTER,
                                opt_label.to_uppercase(),
                                if selected { fonts::bold(11.5) } else { fonts::medium(11.5) },
                                text_col,
                            );
                            if selected {
                                icons::paint(
                                    ip,
                                    Icon::Check,
                                    pos2(item_rect.right() - 14.0, item_rect.center().y),
                                    13.0,
                                    pal.accent,
                                );
                            }

                            if item_resp.clicked() {
                                *current = opt_val;
                                state.open_dropdown = None;
                            }
                        }
                    });
            });

        // Close on click outside or Escape
        if !state.dropdown_opened_this_frame {
            let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
            let clicked_outside = ui.input(|i| {
                i.pointer.any_pressed()
                    && i.pointer.interact_pos().is_some_and(|pos| {
                        !area_resp.response.rect.contains(pos) && !trigger_rect.contains(pos)
                    })
            });
            if esc || clicked_outside {
                state.open_dropdown = None;
            }
        }
    }
}

/// Sleek Panorama color picker row with monospace `#RRGGBB` hex readout + swatch pill.
pub fn panorama_color_row(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    hint: Option<&str>,
    color: &mut [u8; 3],
    baseline_color: [u8; 3],
) {
    panorama_row(ui, id_salt, label, hint, *color != baseline_color, |ui, _hovered| {
        let pal = theme::palette();
        components::color_swatch(ui, color, 54.0, 24.0);
        let hex = format!("#{:02X}{:02X}{:02X}", color[0], color[1], color[2]);
        ui.label(
            RichText::new(hex)
                .font(fonts::mono(12.0))
                .color(pal.text_weak),
        );
    });
}

fn paint_chevron(painter: &egui::Painter, center: Pos2, up: bool, color: Color32) {
    let dir = if up { -1.0 } else { 1.0 };
    let stroke = Stroke::new(1.6, color);
    let left = pos2(center.x - 4.0, center.y - 2.0 * dir);
    let mid = pos2(center.x, center.y + 2.2 * dir);
    let right = pos2(center.x + 4.0, center.y - 2.0 * dir);
    painter.line_segment([left, mid], stroke);
    painter.line_segment([mid, right], stroke);
}
