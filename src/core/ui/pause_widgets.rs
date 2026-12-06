//! Header, action buttons, and Lucide vector icons for the Pause modal.

use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2,
    pos2, vec2,
};

use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

#[derive(Clone, Copy)]
pub enum PauseAction {
    Resume,
    Restart,
    Settings,
    Quit,
}

pub fn render_pause_header(ui: &mut egui::Ui, task_name: &str, remaining: &str) {
    ui.horizontal(|ui| {
        let (icon_rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        let p = ui.painter_at(icon_rect);
        p.rect_filled(
            icon_rect,
            CornerRadius::same(10),
            theme::with_alpha(widgets::target_yellow(), 26),
        );
        icons::paint(&p, Icon::Pause, icon_rect.center(), 18.0, widgets::target_yellow());

        ui.add_space(8.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(
                RichText::new("Paused")
                    .font(fonts::bold(19.0))
                    .color(widgets::text()),
            );
            ui.label(
                RichText::new(format!("{task_name}  ·  {remaining} left"))
                    .font(fonts::mono(11.5))
                    .color(widgets::text_subtle()),
            );
        });
    });
}

pub fn pause_action_button(ui: &mut egui::Ui, size: Vec2, action: PauseAction) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(response.id, response.hovered());
    let p = ui.painter_at(rect);

    let is_primary = matches!(action, PauseAction::Resume);
    let is_quit = matches!(action, PauseAction::Quit);
    let (fill, border, fg) = if is_primary {
        let bg = theme::lerp_color(theme::play_fill(), theme::play_fill_hover(), hover);
        (bg, Stroke::NONE, theme::play_text())
    } else if is_quit {
        let bg = theme::lerp_color(widgets::surface_2(), Color32::from_rgb(52, 26, 34), hover);
        let b = theme::lerp_color(widgets::border(), theme::with_alpha(widgets::negative(), 180), hover);
        (bg, Stroke::new(1.0, b), widgets::text())
    } else {
        let bg = theme::lerp_color(widgets::surface_2(), widgets::surface_hover(), hover);
        let b = theme::lerp_color(widgets::border(), theme::border_hover(), hover);
        (bg, Stroke::new(1.0, b), widgets::text())
    };

    let cr = CornerRadius::same(theme::RADIUS_PILL);
    p.rect_filled(rect, cr, fill);
    if border != Stroke::NONE {
        p.rect_stroke(rect, cr, border, StrokeKind::Inside);
    }

    let (label, keycap, icon, icon_color) = match action {
        PauseAction::Resume => ("Resume", Some("ESC"), Icon::Play, theme::play_text()),
        PauseAction::Restart => ("Restart Round", Some("R"), Icon::Refresh, widgets::accent_cyan()),
        PauseAction::Settings => ("Settings", None, Icon::Sliders, widgets::target_yellow()),
        PauseAction::Quit => ("Quit to Menu", None, Icon::LogOut, widgets::negative()),
    };

    icons::paint(&p, icon, pos2(rect.left() + 22.0, rect.center().y), 15.5, icon_color);
    p.text(
        Pos2::new(rect.left() + 44.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        if is_primary { fonts::bold(14.0) } else { fonts::medium(13.5) },
        fg,
    );

    if let Some(key) = keycap {
        let key_w = if key.len() > 1 { 34.0 } else { 22.0 };
        let key_rect = Rect::from_center_size(
            pos2(rect.right() - 16.0 - key_w * 0.5, rect.center().y),
            vec2(key_w, 20.0),
        );
        let key_bg = if is_primary { theme::with_alpha(fg, 32) } else { widgets::surface() };
        theme::paint_keycap(
            ui.painter_at(key_rect),
            key_rect,
            key,
            key_bg,
            if is_primary { fg } else { widgets::text_weak() },
            !is_primary,
        );
    }

    response
}
