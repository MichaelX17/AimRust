//! Canvas Background selector card for the Appearance screen.
//!
//! Lets players switch between the classic Static Gradient backdrop and the live
//! Animated Blur light-cloud background, and pick any custom animation color
//! while preserving the active Dark / Light base theme.

use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Rect, RichText, Sense, Stroke, StrokeKind,
    pos2, vec2,
};

use super::controls::{color_picker_row, swatch_strip};
use super::section_card;
use crate::core::config::{AppearanceCfg, BackgroundStyle};
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{animated_bg, fonts, theme, widgets};

const ANIMATED_BG_SWATCHES: [([u8; 3], &str); 8] = [
    ([14, 132, 245], "Cobalt Ocean"),
    ([56, 189, 248], "Glacial Cyan"),
    ([79, 70, 229], "Arctic Indigo"),
    ([139, 92, 246], "Electric Violet"),
    ([217, 70, 239], "Magenta Neon"),
    ([244, 63, 94], "Crimson Rose"),
    ([16, 185, 129], "Emerald Aurora"),
    ([245, 158, 11], "Solar Amber"),
];

pub fn render_background_card(ui: &mut egui::Ui, width: f32, draft: &mut AppearanceCfg) {
    section_card(
        ui,
        width,
        Icon::Sparkles,
        widgets::accent_cyan(),
        "Canvas Background",
        "Choose between the classic static gradient or an animated blurry glow over your theme base",
        |ui| {
            let pal = theme::palette();
            let inner_w = ui.available_width();
            let gap = 12.0;
            let opt_w = ((inner_w - gap) * 0.5).max(116.0);
            let tint = Color32::from_rgb(
                draft.animated_bg_color[0],
                draft.animated_bg_color[1],
                draft.animated_bg_color[2],
            );

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if bg_mode_card(
                    ui,
                    opt_w,
                    "Static Gradient",
                    "Clean base with top ambient wash",
                    draft.background_style == BackgroundStyle::Static,
                    false,
                    tint,
                )
                .clicked()
                {
                    draft.background_style = BackgroundStyle::Static;
                }
                if bg_mode_card(
                    ui,
                    opt_w,
                    "Animated Blur",
                    "Drifting blurred light clouds",
                    draft.background_style == BackgroundStyle::Animated,
                    true,
                    tint,
                )
                .clicked()
                {
                    draft.background_style = BackgroundStyle::Animated;
                }
            });

            if draft.background_style == BackgroundStyle::Animated {
                ui.add_space(16.0);
                theme::divider(ui);
                ui.add_space(14.0);

                color_picker_row(
                    ui,
                    "Animation Color",
                    "Color of the drifting clouds (base stays Dark or Light from theme)",
                    &mut draft.animated_bg_color,
                );
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    swatch_strip(ui, &ANIMATED_BG_SWATCHES, &mut draft.animated_bg_color);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if draft.animated_bg_color != draft.accent
                            && theme::pill_action(
                                ui,
                                None,
                                "Match Accent",
                                theme::ButtonTone::Secondary,
                                24.0,
                            )
                            .clicked()
                        {
                            draft.animated_bg_color = draft.accent;
                        }
                    });
                });

                ui.add_space(8.0);
                let mode_note = if pal.dark_mode {
                    "Blends luminous clouds over your Dark theme base."
                } else {
                    "Blends airy daylight clouds over your Light theme base."
                };
                ui.label(
                    RichText::new(mode_note)
                        .font(fonts::regular(11.0))
                        .color(pal.text_subtle),
                );
            }
        },
    );
}

fn bg_mode_card(
    ui: &mut egui::Ui,
    width: f32,
    title: &str,
    subtitle: &str,
    active: bool,
    animated: bool,
    tint: Color32,
) -> egui::Response {
    let pal = theme::palette();
    let height = 104.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = if active {
        theme::lerp_color(pal.surface_2, pal.accent, if pal.dark_mode { 0.14 } else { 0.10 })
    } else {
        theme::lerp_color(pal.surface_2, pal.surface_hover, hover * 0.85)
    };
    let border = if active {
        pal.accent
    } else {
        theme::lerp_color(pal.border, pal.border_hover, hover)
    };
    let cr = CornerRadius::same(pal.radius_md);
    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);
    if active || pal.border_enabled {
        p.rect_stroke(
            rect,
            cr,
            Stroke::new(if active { 1.5 } else { 1.0 }, border),
            StrokeKind::Inside,
        );
    }

    // Mini visual canvas preview strip
    let thumb = Rect::from_min_size(rect.min + vec2(10.0, 10.0), vec2(rect.width() - 20.0, 44.0));
    let tcr = CornerRadius::same(pal.radius_sm);
    if animated {
        let tp = ui.painter_at(thumb);
        animated_bg::paint_animated_preview(ui.ctx(), &tp, thumb, pal.bg, tint, pal.dark_mode);
        // Soft rounded inner bezel so the animated preview blends cleanly into the card
        tp.rect_stroke(
            thumb,
            tcr,
            Stroke::new(1.0, theme::with_alpha(pal.border_hover, 160)),
            StrokeKind::Inside,
        );
    } else {
        p.rect_filled(thumb, tcr, pal.bg);
        let top_a = if pal.dark_mode { 46 } else { 52 };
        theme::paint_rounded_gradient(
            &p,
            thumb,
            pal.radius_sm as f32,
            theme::with_alpha(pal.accent, top_a),
            theme::with_alpha(pal.highlight, top_a / 2),
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
        );
        p.rect_stroke(thumb, tcr, Stroke::new(1.0, pal.border), StrokeKind::Inside);
    }

    // Mini glass card silhouette inside the thumbnail to illustrate contrast
    let mini_card = Rect::from_center_size(thumb.center(), vec2(thumb.width() * 0.44, 18.0));
    p.rect_filled(
        mini_card,
        CornerRadius::same(4),
        theme::with_alpha(pal.surface, 232),
    );
    p.rect_stroke(
        mini_card,
        CornerRadius::same(4),
        Stroke::new(1.0, pal.border),
        StrokeKind::Inside,
    );

    // Title + subtitle
    let text_y = thumb.bottom() + 15.0;
    let text_right = (rect.right() - if active { 32.0 } else { 12.0 }).max(rect.left() + 40.0);
    let tp = ui.painter_at(Rect::from_min_max(
        pos2(rect.left() + 12.0, thumb.bottom()),
        pos2(text_right, rect.bottom()),
    ));
    tp.text(
        pos2(rect.left() + 12.0, text_y),
        Align2::LEFT_CENTER,
        title,
        fonts::bold(12.5),
        pal.text,
    );
    tp.text(
        pos2(rect.left() + 12.0, text_y + 15.0),
        Align2::LEFT_CENTER,
        subtitle,
        fonts::regular(10.5),
        pal.text_subtle,
    );

    if active {
        let check_c = pos2(rect.right() - 18.0, text_y + 7.0);
        p.circle_filled(check_c, 8.5, pal.accent);
        icons::paint(&p, Icon::Check, check_c, 10.5, pal.on_accent);
    }

    resp
}
