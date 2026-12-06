//! Animated red-hover Exit button and confirmation modal rendered across launcher screens.

use bevy::prelude::*;
use bevy_egui::egui::{
    self, Align, Color32, CornerRadius, Id, Key, Layout, Margin, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Vec2, pos2,
};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme};

const EXIT_MODAL_KEY: &str = "aimrust_exit_confirm_open";
const EXIT_RED: Color32 = Color32::from_rgb(220, 48, 62);
const EXIT_RED_BORDER: Color32 = Color32::from_rgb(245, 92, 104);

pub fn is_open(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(Id::new(EXIT_MODAL_KEY)))
        .unwrap_or(false)
}

pub fn set_open(ctx: &egui::Context, open: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::new(EXIT_MODAL_KEY), open));
}

/// Circular glass Exit button that smoothly animates from neutral to crimson red on hover.
/// Clicking opens the Exit Confirmation modal instead of quitting immediately.
pub fn exit_icon_button(ui: &mut egui::Ui, size: f32) {
    let pal = theme::palette();
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Exit AimRust");

    let hover = ui
        .ctx()
        .animate_bool_with_time(resp.id, resp.hovered(), 0.18);

    let fill = theme::lerp_color(pal.capsule_bg, EXIT_RED, hover);
    let fg = theme::lerp_color(pal.text_weak, Color32::WHITE, hover);
    let cr = CornerRadius::same(theme::RADIUS_PILL);

    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);

    if pal.border_enabled || hover > 0.02 {
        let base_stroke = if pal.border_enabled {
            pal.border
        } else {
            Color32::TRANSPARENT
        };
        let stroke = theme::lerp_color(base_stroke, EXIT_RED_BORDER, hover);
        if stroke.a() > 0 {
            p.rect_stroke(rect, cr, Stroke::new(1.0, stroke), StrokeKind::Inside);
        }
    }

    icons::paint(&p, Icon::LogOut, rect.center(), size * 0.46, fg);

    if resp.clicked() {
        set_open(ui.ctx(), true);
    }
}

/// Centered confirmation modal asking the user to confirm before exiting AimRust.
pub fn render_exit_confirm_modal(
    ctx: &egui::Context,
    screen_size: Vec2,
    exit: &mut MessageWriter<AppExit>,
) {
    let open = is_open(ctx);
    let anim = ctx.animate_bool_with_time(Id::new("aimrust_exit_modal_anim"), open, 0.16);
    if !open && anim <= 0.005 {
        return;
    }

    if open && ctx.input(|i| i.key_pressed(Key::Escape)) {
        set_open(ctx, false);
        return;
    }

    let pal = theme::palette();
    let screen = Rect::from_min_size(Pos2::ZERO, screen_size);

    // Dimmed backdrop
    let backdrop = egui::Area::new(Id::new("exit_confirm_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let alpha = (pal.backdrop.a() as f32 * anim).round() as u8;
            ui.painter().rect_filled(
                rect,
                CornerRadius::ZERO,
                theme::with_alpha(pal.backdrop, alpha),
            );
            resp
        });
    if open && backdrop.inner.clicked() {
        set_open(ctx, false);
        return;
    }

    let card_w = (screen.width() - 40.0).clamp(280.0, 396.0);
    let slide_y = (1.0 - anim) * 10.0;
    let card_pos = pos2(
        screen.center().x - card_w * 0.5,
        screen.center().y - 96.0 + slide_y,
    );

    let mut close_now = false;
    let mut confirm_exit = false;

    egui::Area::new(Id::new("exit_confirm_card"))
        .order(egui::Order::Tooltip)
        .fixed_pos(card_pos)
        .show(ctx, |ui| {
            ui.multiply_opacity(anim.clamp(0.0, 1.0));
            let stroke = if pal.border_enabled {
                Stroke::new(1.0, theme::lerp_color(pal.border, EXIT_RED, 0.35))
            } else {
                Stroke::NONE
            };
            let frame_resp = egui::Frame::new()
                .fill(pal.surface)
                .stroke(stroke)
                .corner_radius(CornerRadius::same(pal.radius_panel))
                .inner_margin(Margin::symmetric(22, 20))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 16],
                    blur: 40,
                    spread: 0,
                    color: Color32::from_black_alpha(if pal.dark_mode { 170 } else { 48 }),
                })
                .show(ui, |ui| {
                    ui.set_width((card_w - 44.0).max(220.0));
                    ui.spacing_mut().item_spacing.y = 0.0;

                    ui.horizontal(|ui| {
                        let (badge, _) = ui.allocate_exact_size(Vec2::splat(38.0), Sense::hover());
                        let p = ui.painter_at(badge);
                        p.rect_filled(
                            badge,
                            CornerRadius::same(theme::RADIUS_PILL),
                            theme::with_alpha(EXIT_RED, 30),
                        );
                        icons::paint(&p, Icon::LogOut, badge.center(), 17.0, EXIT_RED_BORDER);
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.label(
                                RichText::new("Exit AimRust?")
                                    .font(fonts::bold(17.0))
                                    .color(pal.text),
                            );
                            ui.label(
                                RichText::new("Are you sure you want to close the game?")
                                    .font(fonts::regular(12.5))
                                    .color(pal.text_weak),
                            );
                        });
                    });

                    ui.add_space(14.0);
                    ui.label(
                        RichText::new("All scores, telemetry, and appearance settings are saved automatically.")
                            .font(fonts::regular(11.5))
                            .color(pal.text_subtle),
                    );

                    ui.add_space(16.0);
                    theme::divider(ui);
                    ui.add_space(14.0);

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        if theme::pill_action(
                            ui,
                            Some(Icon::LogOut),
                            "Exit Game",
                            theme::ButtonTone::Danger,
                            36.0,
                        )
                        .clicked()
                        {
                            confirm_exit = true;
                        }
                        if theme::pill_action(
                            ui,
                            None,
                            "Cancel",
                            theme::ButtonTone::Secondary,
                            36.0,
                        )
                        .clicked()
                        {
                            close_now = true;
                        }
                    });
                });

            if pal.specular_rim {
                let rect = frame_resp.response.rect;
                let inset = pal.radius_panel as f32;
                if rect.width() > inset * 2.0 + 12.0 {
                    ui.painter().line_segment(
                        [
                            pos2(rect.left() + inset, rect.top() + 0.75),
                            pos2(rect.right() - inset, rect.top() + 0.75),
                        ],
                        Stroke::new(1.0, theme::lerp_color(pal.specular, EXIT_RED, 0.25)),
                    );
                }
            }
        });

    if confirm_exit {
        set_open(ctx, false);
        exit.write(AppExit::Success);
    } else if close_now {
        set_open(ctx, false);
    }
}
