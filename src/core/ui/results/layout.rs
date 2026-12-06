use bevy_egui::egui::{
    self, Align, CornerRadius, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::state::AppState;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

pub const ACTIONS_HEIGHT: f32 = 44.0;
pub const SECTION_GAP: f32 = 16.0;

pub fn render_twin_row(
    ui: &mut egui::Ui,
    width: f32,
    height: f32,
    gap: f32,
    render_left: impl FnOnce(&mut egui::Ui, Vec2),
    render_right: impl FnOnce(&mut egui::Ui, Vec2),
) {
    let card_w = (width - gap) * 0.5;
    let (row_area, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let left_rect = Rect::from_min_size(row_area.min, Vec2::new(card_w, height));
    let right_rect = Rect::from_min_size(
        Pos2::new(left_rect.right() + gap, row_area.top()),
        Vec2::new(card_w, height),
    );

    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    render_left(&mut left_ui, Vec2::new(card_w, height));

    let mut right_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::top_down(Align::Min)),
    );
    render_right(&mut right_ui, Vec2::new(card_w, height));
}

/// Stylized pill Play Again & Go Menu action bar with smooth hover animations.
pub fn render_actions(
    ui: &mut egui::Ui,
    width: f32,
    interactive: bool,
    next_state: &mut bevy::prelude::NextState<AppState>,
) {
    let gap = 14.0;
    let btn_w = ((width - gap) * 0.5).clamp(160.0, 260.0);
    let total_w = btn_w * 2.0 + gap;
    let side_pad = ((width - total_w) * 0.5).max(0.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        if side_pad > 0.0 {
            ui.add_space(side_pad);
        }

        if action_pill(ui, Vec2::new(btn_w, ACTIONS_HEIGHT), interactive, false).clicked()
            && interactive
        {
            next_state.set(AppState::Menu);
        }

        ui.add_space(gap);

        if action_pill(ui, Vec2::new(btn_w, ACTIONS_HEIGHT), interactive, true).clicked()
            && interactive
        {
            next_state.set(AppState::Countdown);
        }
    });
}

fn action_pill(ui: &mut egui::Ui, size: Vec2, interactive: bool, primary: bool) -> egui::Response {
    let sense = if interactive { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    let response = if interactive {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    };
    let hover = ui
        .ctx()
        .animate_bool_responsive(response.id, interactive && response.hovered());

    let (fill, border, fg) = if primary {
        let bg = if !interactive {
            theme::play_fill().gamma_multiply(0.55)
        } else {
            theme::lerp_color(theme::play_fill(), theme::play_fill_hover(), hover)
        };
        (bg, Stroke::NONE, theme::play_text())
    } else {
        let bg = theme::lerp_color(widgets::surface_2(), widgets::surface_hover(), hover);
        let b = theme::lerp_color(widgets::border(), theme::border_hover(), hover);
        (bg, Stroke::new(1.0, b), widgets::text())
    };

    let cr = CornerRadius::same(theme::RADIUS_PILL);
    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);
    if border != Stroke::NONE {
        p.rect_stroke(rect, cr, border, StrokeKind::Inside);
    }

    let (label, key, icon, key_w) = if primary {
        ("Play Again", "SPACE", Icon::Play, 44.0)
    } else {
        ("Go Menu", "ESC", Icon::Dashboard, 32.0)
    };
    let font = if primary { fonts::bold(14.0) } else { fonts::medium(14.0) };
    let galley = ui.painter().layout_no_wrap(label.to_string(), font, fg);
    let content_w = 22.0 + galley.size().x + 12.0 + key_w;
    let start_x = rect.center().x - content_w * 0.5;
    let cy = rect.center().y;

    let icon_col = if primary { fg } else { widgets::text_weak() };
    icons::paint(&p, icon, pos2(start_x + 7.0, cy), 15.0, icon_col);
    p.galley(pos2(start_x + 22.0, cy - galley.size().y * 0.5), galley, fg);

    let key_rect = Rect::from_center_size(
        pos2(start_x + content_w - key_w * 0.5, cy),
        vec2(key_w, 20.0),
    );
    let key_bg = if primary { theme::with_alpha(fg, 32) } else { widgets::surface() };
    theme::paint_keycap(
        ui.painter_at(key_rect),
        key_rect,
        key,
        key_bg,
        if primary { fg } else { widgets::text_weak() },
        !primary,
    );

    response
}
