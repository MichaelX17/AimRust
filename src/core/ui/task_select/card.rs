use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::storage::Scores;
use crate::core::task_api::{ScoringMode, TaskInfo};
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

pub fn render_task_card(
    ui: &mut egui::Ui,
    task: &TaskInfo,
    selected: bool,
    scores: &Scores,
    _accent: Color32,
    size: Vec2,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(response.id, response.hovered());
    let p = ui.painter_at(rect);

    let accent_rim = if selected {
        Some(widgets::accent_cyan())
    } else {
        None
    };
    theme::paint_bento_card(&p, rect, hover, accent_rim);

    let inner = rect.shrink2(vec2(16.0, 14.0));

    // Top-right category pills
    let (mode_text, mode_color) = match task.scoring {
        ScoringMode::Click => ("CLICK", widgets::accent_cyan()),
        ScoringMode::Tracking => ("TRACKING", widgets::accent_violet()),
    };
    let tag_w = if task.scoring == ScoringMode::Tracking { 74.0 } else { 56.0 };
    let tag_rect = Rect::from_min_size(pos2(inner.right() - tag_w, inner.top()), vec2(tag_w, 20.0));
    paint_tag(&p, tag_rect, mode_text, mode_color);

    if task.is_sniper_mode {
        let sniper_rect = Rect::from_min_size(pos2(tag_rect.left() - 62.0, inner.top()), vec2(56.0, 20.0));
        paint_tag(&p, sniper_rect, "SNIPER", widgets::target_yellow());
    }

    // Scenario Title
    let title_clip = Rect::from_min_max(inner.min, pos2(tag_rect.left() - 10.0, inner.top() + 26.0));
    ui.painter_at(title_clip).text(
        inner.left_top(),
        Align2::LEFT_TOP,
        task.name,
        fonts::bold(15.5),
        widgets::text(),
    );

    // Description
    let desc_clip = Rect::from_min_max(pos2(inner.left(), inner.top() + 28.0), pos2(inner.right(), inner.bottom() - 34.0));
    let desc_galley = ui.painter().layout(
        task.description.to_string(),
        fonts::regular(12.0),
        widgets::text_weak(),
        inner.width(),
    );
    ui.painter_at(desc_clip).galley(desc_clip.left_top(), desc_galley, widgets::text_weak());

    // Subtle hairline footer divider
    let div_y = inner.bottom() - 28.0;
    p.line_segment([pos2(inner.left(), div_y), pos2(inner.right(), div_y)], Stroke::new(1.0, theme::divider_color()));

    // Bottom row: Personal Best & animated Play affordance
    let best_score = scores
        .tasks
        .get(task.id)
        .and_then(|t| t.best.values().map(|b| b.score).max());
    let bottom_y = inner.bottom() - 10.0;
    let best_text = match best_score {
        Some(s) => format!("PB  {}", widgets::thousands(s as i64)),
        None => "No record yet".to_string(),
    };
    p.text(
        pos2(inner.left(), bottom_y),
        Align2::LEFT_CENTER,
        best_text,
        fonts::mono(11.5),
        if best_score.is_some() { widgets::accent_cyan() } else { widgets::text_subtle() },
    );

    let play_col = if selected {
        widgets::accent_cyan()
    } else {
        theme::lerp_color(widgets::text_subtle(), widgets::accent_cyan(), hover)
    };
    let label = if selected { "Selected" } else { "Play / Setup" };
    p.text(
        pos2(inner.right() - 18.0, bottom_y),
        Align2::RIGHT_CENTER,
        label,
        fonts::medium(11.5),
        play_col,
    );
    icons::paint(&p, Icon::ArrowRight, pos2(inner.right() - 6.0, bottom_y), 12.5, play_col);

    response.clicked()
}

fn paint_tag(p: &egui::Painter, rect: Rect, text: &str, color: Color32) {
    let cr = CornerRadius::same(theme::RADIUS_PILL);
    p.rect_filled(rect, cr, theme::with_alpha(color, 26));
    p.rect_stroke(rect, cr, Stroke::new(1.0, theme::with_alpha(color, 72)), StrokeKind::Inside);
    p.text(rect.center(), Align2::CENTER_CENTER, text, fonts::mono(9.5), color);
}
