use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Id, Layout, Rect, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

use crate::core::config::{CrosshairCfg, CrosshairStyle, Settings};
use crate::core::ui::crosshair::draw_crosshair;
use crate::core::ui::crosshair_preview::render_crosshair_preview_box_sized;
use crate::core::ui::{fonts, theme, widgets};
use super::components::{self, ROW_GAP, ROW_HEIGHT};
use super::state::CrosshairBackdrop;

pub fn crosshair_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    let avail = ui.available_width();

    if avail >= 360.0 {
        // Hero Crosshair layout: left column with all 6 aligned controls, right column with Live Preview
        let preview_col_w = 122.0;
        let col_gap = 16.0;
        let controls_w = (avail - preview_col_w - col_gap).max(200.0);

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = col_gap;

            ui.allocate_ui_with_layout(
                egui::vec2(controls_w, 6.0 * ROW_HEIGHT + 5.0 * ROW_GAP),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_min_width(controls_w);
                    ui.set_max_width(controls_w);
                    ui.spacing_mut().item_spacing.y = ROW_GAP;
                    crosshair_control_rows(ui, settings);
                },
            );

            ui.allocate_ui_with_layout(
                egui::vec2(preview_col_w, 6.0 * ROW_HEIGHT + 5.0 * ROW_GAP),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.add_space(32.0);
                    render_crosshair_preview_box_sized(ui, &settings.crosshair, 106.0);
                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new("LIVE PREVIEW")
                            .size(10.5)
                            .strong()
                            .color(widgets::text_subtle()),
                    );
                },
            );
        });
    } else {
        // Narrow stacked layout: centered preview on top, then all 6 labeled control rows
        ui.vertical_centered(|ui| {
            render_crosshair_preview_box_sized(ui, &settings.crosshair, 84.0);
        });
        ui.add_space(4.0);
        crosshair_control_rows(ui, settings);
    }
}

fn crosshair_control_rows(ui: &mut egui::Ui, settings: &mut Settings) {
    components::slider_row(ui, "Size", &mut settings.crosshair.size, 1.0..=40.0, 1, None);
    components::slider_row(
        ui,
        "Thickness",
        &mut settings.crosshair.thickness,
        1.0..=10.0,
        1,
        None,
    );
    components::slider_row(ui, "Gap", &mut settings.crosshair.gap, 0.0..=30.0, 1, None);

    // Style dropdown row
    let row_w = ui.available_width();
    ui.allocate_ui_with_layout(
        egui::vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Style")
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("crosshair_style")
                    .selected_text(settings.crosshair.style.as_str())
                    .width(108.0)
                    .show_ui(ui, |ui| {
                        for style in [
                            CrosshairStyle::Cross,
                            CrosshairStyle::Dot,
                            CrosshairStyle::Circle,
                            CrosshairStyle::T,
                        ] {
                            ui.selectable_value(
                                &mut settings.crosshair.style,
                                style,
                                style.as_str(),
                            );
                        }
                    });
            });
        },
    );

    // Color swatch row
    ui.allocate_ui_with_layout(
        egui::vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Color")
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                components::color_swatch(ui, &mut settings.crosshair.color, 56.0, 22.0);
            });
        },
    );

    // Outline toggle row
    components::toggle_row(ui, "Outline", &mut settings.crosshair.outline);
}

/// Wide panoramic crosshair preview viewport with selectable arena backdrop tone.
pub fn render_crosshair_stage(
    ui: &mut egui::Ui,
    cfg: &CrosshairCfg,
    backdrop: &mut CrosshairBackdrop,
) {
    let pal = theme::palette();
    let w = ui.available_width();
    let h = 132.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());

    let (bg_top, bg_bot, grid_col, text_col) = match *backdrop {
        CrosshairBackdrop::Dark => (
            Color32::from_rgb(12, 16, 24),
            Color32::from_rgb(20, 26, 38),
            Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            Color32::from_rgba_unmultiplied(220, 230, 244, 150),
        ),
        CrosshairBackdrop::Slate => (
            Color32::from_rgb(66, 76, 92),
            Color32::from_rgb(84, 96, 114),
            Color32::from_rgba_unmultiplied(255, 255, 255, 22),
            Color32::from_rgba_unmultiplied(245, 248, 252, 195),
        ),
        CrosshairBackdrop::Bright => (
            Color32::from_rgb(214, 222, 234),
            Color32::from_rgb(232, 238, 246),
            Color32::from_rgba_unmultiplied(15, 23, 42, 18),
            Color32::from_rgba_unmultiplied(15, 23, 42, 170),
        ),
    };

    let cr = CornerRadius::same(pal.radius_md.min(12));
    let p = ui.painter_at(rect);
    theme::paint_rounded_gradient(
        &p,
        rect,
        pal.radius_md.min(12) as f32,
        bg_top,
        bg_top,
        bg_bot,
        bg_bot,
    );

    let step = 24.0;
    let mut x = rect.center().x % step;
    while x < rect.width() {
        let px = rect.left() + x;
        p.line_segment([pos2(px, rect.top()), pos2(px, rect.bottom())], Stroke::new(1.0, grid_col));
        x += step;
    }
    let mut y = rect.center().y % step;
    while y < rect.height() {
        let py = rect.top() + y;
        p.line_segment([pos2(rect.left(), py), pos2(rect.right(), py)], Stroke::new(1.0, grid_col));
        y += step;
    }

    let clipped = ui.painter_at(rect.shrink(4.0));
    draw_crosshair(&clipped, rect.center(), cfg);

    p.text(
        pos2(rect.left() + 14.0, rect.top() + 16.0),
        Align2::LEFT_CENTER,
        format!("LIVE PREVIEW · {}", cfg.style.as_str().to_uppercase()),
        fonts::bold(10.0),
        text_col,
    );

    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }

    let pill_bar = Rect::from_min_max(
        pos2(rect.right() - 160.0, rect.top() + 8.0),
        pos2(rect.right() - 10.0, rect.top() + 30.0),
    );
    let mut bar_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(pill_bar)
            .layout(Layout::right_to_left(Align::Center)),
    );
    bar_ui.spacing_mut().item_spacing.x = 4.0;
    for tone in CrosshairBackdrop::ALL.into_iter().rev() {
        let active = *backdrop == tone;
        let (r, resp) = bar_ui.allocate_exact_size(vec2(44.0, 20.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let h = bar_ui
            .ctx()
            .animate_bool_responsive(Id::new(("xhair_bg_pill", tone.label())), resp.hovered());
        let fill = if active {
            pal.accent
        } else {
            theme::with_alpha(pal.surface, (165.0 + h * 55.0).round() as u8)
        };
        let fg = if active {
            pal.on_accent
        } else {
            theme::lerp_color(pal.text_weak, pal.text, h)
        };
        let bp = bar_ui.painter();
        bp.rect_filled(r, CornerRadius::same(10), fill);
        bp.text(
            r.center(),
            Align2::CENTER_CENTER,
            tone.label(),
            if active { fonts::bold(10.0) } else { fonts::medium(10.0) },
            fg,
        );
        if resp.clicked() {
            *backdrop = tone;
        }
    }

    ui.add_space(6.0);
}
