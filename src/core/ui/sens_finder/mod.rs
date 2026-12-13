//! Adaptive Sensitivity Finder UI screens & shared Heronite glass components.
//!
//! Uses AimRust's `theme::palette()`, `theme::pill_action`, `theme::divider`,
//! `icons::paint`, and `widgets::*` tokens for 1:1 visual parity across themes.

pub mod history_panel;
pub mod hud;
pub mod results;
mod results_charts;
mod results_hero;
pub mod setup;
mod setup_cards;

use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Margin, Rect, RichText, Sense, Stroke, StrokeKind,
    Vec2, pos2, vec2,
};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

pub use hud::{sens_finder_hud_ui, sens_finder_pause_ui};
pub use results::sens_finder_results_ui;
pub use setup::sens_finder_setup_ui;

/// Full-width responsive Heronite glass section card with icon badge, divider, and specular rim.
pub fn section_card(
    ui: &mut egui::Ui,
    width: f32,
    icon: Icon,
    icon_color: Color32,
    title: &str,
    subtitle: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    section_card_sized(ui, width, None, icon, icon_color, title, subtitle, body);
}

/// Same as [`section_card`] with an optional exact minimum outer height so twin columns align
/// pixel-for-pixel at the bottom edge.
#[allow(clippy::too_many_arguments)]
pub fn section_card_sized(
    ui: &mut egui::Ui,
    width: f32,
    min_outer_height: Option<f32>,
    icon: Icon,
    icon_color: Color32,
    title: &str,
    subtitle: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    let pal = theme::palette();
    let frame = egui::Frame::new()
        .fill(pal.surface)
        .stroke(if pal.border_enabled {
            Stroke::new(1.0, pal.border)
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::same(pal.radius_panel))
        .inner_margin(Margin::symmetric(20, 18));

    let resp = frame.show(ui, |ui| {
        ui.set_width((width - 40.0).max(180.0));
        if let Some(h) = min_outer_height {
            ui.set_min_height((h - 36.0).max(0.0));
        }
        ui.spacing_mut().item_spacing.y = 0.0;

        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
            let p = ui.painter_at(icon_rect);
            p.rect_filled(
                icon_rect,
                CornerRadius::same(pal.radius_sm),
                theme::with_alpha(icon_color, 26),
            );
            icons::paint(&p, icon, icon_rect.center(), 15.0, icon_color);
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.label(RichText::new(title).font(fonts::bold(14.5)).color(pal.text));
                ui.label(
                    RichText::new(subtitle)
                        .font(fonts::regular(11.5))
                        .color(pal.text_subtle),
                );
            });
        });

        ui.add_space(12.0);
        theme::divider(ui);
        ui.add_space(14.0);

        body(ui);
    });

    paint_specular_rim(ui.painter(), resp.response.rect, pal.radius_panel as f32);
}

/// Paints the top specular rim highlight when enabled in the active `UiPalette`.
pub fn paint_specular_rim(painter: &egui::Painter, rect: Rect, inset: f32) {
    let pal = theme::palette();
    if pal.specular_rim && rect.width() > inset * 2.0 + 16.0 {
        painter.line_segment(
            [
                pos2(rect.left() + inset, rect.top() + 0.75),
                pos2(rect.right() - inset, rect.top() + 0.75),
            ],
            Stroke::new(1.0, pal.specular),
        );
    }
}

/// Fixed-height status badge pill (never stretches vertically inside horizontal headers).
pub fn status_pill(ui: &mut egui::Ui, label: &str, color: Color32) {
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), fonts::bold(11.0), color);
    let size = vec2((galley.size().x + 20.0).ceil(), 26.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let p = ui.painter_at(rect);
    let cr = CornerRadius::same(theme::RADIUS_PILL);
    p.rect_filled(rect, cr, theme::with_alpha(color, 28));
    p.rect_stroke(rect, cr, Stroke::new(1.0, theme::with_alpha(color, 110)), StrokeKind::Inside);
    p.galley(
        pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        color,
    );
}

/// Equal-width animated pill/tile button for DPI presets, distances, and game selectors.
pub fn grid_option_button(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    label: &str,
    sublabel: Option<&str>,
    selected: bool,
) -> egui::Response {
    let pal = theme::palette();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = if selected {
        theme::lerp_color(pal.surface_2, pal.accent, if pal.dark_mode { 0.20 } else { 0.16 })
    } else {
        theme::lerp_color(pal.surface_2, pal.surface_hover, hover)
    };
    let border = if selected {
        pal.accent
    } else {
        theme::lerp_color(pal.border, pal.border_hover, hover)
    };
    let cr = CornerRadius::same(pal.radius_md);
    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);
    if pal.border_enabled || selected {
        p.rect_stroke(
            rect,
            cr,
            Stroke::new(if selected { 1.5 } else { 1.0 }, border),
            StrokeKind::Inside,
        );
    }

    let fg = if selected { pal.accent } else { pal.text };
    if let Some(sub) = sublabel {
        p.text(
            pos2(rect.center().x, rect.center().y - 7.0),
            Align2::CENTER_CENTER,
            label,
            fonts::bold(12.5),
            fg,
        );
        p.text(
            pos2(rect.center().x, rect.center().y + 9.0),
            Align2::CENTER_CENTER,
            sub,
            fonts::mono(10.0),
            pal.text_subtle,
        );
    } else {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            if selected { fonts::bold(12.5) } else { fonts::medium(12.5) },
            fg,
        );
    }
    resp
}

/// Inset metric tile matching `results/session_card.rs` (vertical accent bar + kicker + mono value).
#[allow(clippy::too_many_arguments)]
pub fn paint_metric_tile(
    p: &egui::Painter,
    rect: Rect,
    kicker: &str,
    value: &str,
    value_color: Color32,
    accent: Color32,
    footer: &str,
    badge: Option<(&str, Color32)>,
) {
    let pal = theme::palette();
    let cr = CornerRadius::same(pal.radius_md);
    p.rect_filled(rect, cr, widgets::surface_2());
    if pal.border_enabled {
        p.rect_stroke(rect, cr, Stroke::new(1.0, widgets::border()), StrokeKind::Inside);
    }
    p.rect_filled(
        Rect::from_min_size(rect.min + Vec2::new(12.0, 14.0), Vec2::new(3.5, rect.height() - 28.0)),
        CornerRadius::same(2),
        accent,
    );

    let x = rect.left() + 26.0;
    p.text(pos2(x, rect.top() + 18.0), Align2::LEFT_CENTER, kicker, fonts::bold(10.0), widgets::text_subtle());
    if let Some((b_txt, b_col)) = badge {
        p.text(pos2(rect.right() - 14.0, rect.top() + 18.0), Align2::RIGHT_CENTER, b_txt, fonts::mono(10.5), b_col);
    }
    p.text(pos2(x, rect.center().y + 2.0), Align2::LEFT_CENTER, value, fonts::mono(28.0), value_color);
    p.text(pos2(x, rect.bottom() - 16.0), Align2::LEFT_CENTER, footer, fonts::regular(11.0), widgets::text_weak());
}

/// Full-width primary Heronite CTA pill button with icon and smooth hover lerp.
pub fn primary_cta_pill(ui: &mut egui::Ui, width: f32, height: f32, icon: Icon, label: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = theme::lerp_color(theme::play_fill(), theme::play_fill_hover(), hover);
    let fg = theme::play_text();
    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(theme::RADIUS_PILL), fill);

    let galley = p.layout_no_wrap(label.to_owned(), fonts::bold(14.0), fg);
    let total_w = 18.0 + 8.0 + galley.size().x;
    let start_x = rect.center().x - total_w * 0.5;
    icons::paint(&p, icon, pos2(start_x + 8.0, rect.center().y), 15.0, fg);
    p.galley(pos2(start_x + 24.0, rect.center().y - galley.size().y * 0.5), galley, fg);
    resp
}
