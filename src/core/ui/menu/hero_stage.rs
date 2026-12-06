//! Heronite-inspired atmospheric Hero Stage at the top of the Overview screen.
//!
//! Displays the rotating featured scenario with manual prev/next capsule controls,
//! a crisp pure-light Play pill (`#F3F5F7`), Setup Round & Sandbox actions, and
//! a responsive right-hand (or stacked) telemetry summary.

use bevy::prelude::*;
use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Pos2, Rect, RichText, Sense, Stroke,
    StrokeKind, Vec2, pos2, vec2,
};

use super::FeaturedTaskRotation;
use super::stats::{DAILY_GOAL_HITS, DashStats};
use crate::core::round::RoundDuration;
use crate::core::state::AppState;
use crate::core::storage::Scores;
use crate::core::task_api::SelectedTask;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

pub struct HeroStageParams<'a> {
    pub featured_id: &'static str,
    pub featured_name: &'static str,
    pub featured_desc: &'static str,
    pub selected: &'a mut SelectedTask,
    pub duration: &'a mut RoundDuration,
    pub scores: &'a Scores,
    pub stats: &'a DashStats,
    pub rotation: &'a mut FeaturedTaskRotation,
    pub next_state: &'a mut NextState<AppState>,
}

pub fn render_hero_stage(ui: &mut egui::Ui, width: f32, params: HeroStageParams) {
    let HeroStageParams {
        featured_id,
        featured_name,
        featured_desc,
        selected,
        duration,
        scores,
        stats,
        rotation,
        next_state,
    } = params;

    let is_wide = width >= 820.0;
    let pad_x = if width < 600.0 { 18.0 } else { 26.0 };
    let pad_y = 22.0;
    let height = if is_wide {
        194.0
    } else if width >= 500.0 {
        292.0
    } else {
        336.0
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());

    paint_hero_surface(ui.painter(), rect);

    let inner = rect.shrink2(vec2(pad_x, pad_y));
    let mut content = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(Layout::top_down(Align::Min)),
    );
    content.set_clip_rect(rect);

    let best_score = scores
        .tasks
        .get(featured_id)
        .and_then(|ts| ts.best.values().map(|b| b.score).max());

    if is_wide {
        let right_w = (inner.width() * 0.39).clamp(290.0, 420.0);
        let left_w = (inner.width() - right_w - 24.0).max(240.0);

        let left_rect = Rect::from_min_size(inner.min, vec2(left_w, inner.height()));
        let right_rect = Rect::from_min_size(
            pos2(inner.right() - right_w, inner.top()),
            vec2(right_w, inner.height()),
        );

        let mut left_ui = content.new_child(
            egui::UiBuilder::new()
                .max_rect(left_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        render_hero_left(
            &mut left_ui,
            featured_id,
            featured_name,
            featured_desc,
            selected,
            duration,
            rotation,
            next_state,
        );

        let mut right_ui = content.new_child(
            egui::UiBuilder::new()
                .max_rect(right_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        render_hero_telemetry(&mut right_ui, best_score, stats, inner.height());
    } else {
        render_hero_left(
            &mut content,
            featured_id,
            featured_name,
            featured_desc,
            selected,
            duration,
            rotation,
            next_state,
        );
        content.add_space(16.0);
        let tray_h = content.available_height().clamp(80.0, 96.0);
        render_hero_telemetry(&mut content, best_score, stats, tray_h);
    }
}

fn paint_hero_surface(p: &egui::Painter, rect: Rect) {
    let pal = theme::palette();
    let r = CornerRadius::same(pal.radius_panel);
    p.rect_filled(rect, r, pal.surface);

    // True rounded-rectangle gradient mesh inset inside the stroke so corners stay razor-clean
    if pal.ambient_glow > 0.01 {
        let g = pal.ambient_glow;
        let a_tl = ((if pal.dark_mode { 26.0 } else { 32.0 }) * g).round() as u8;
        let a_tr = ((if pal.dark_mode { 7.0 } else { 10.0 }) * g).round() as u8;
        let a_br = ((if pal.dark_mode { 18.0 } else { 22.0 }) * g).round() as u8;
        theme::paint_rounded_gradient(
            p,
            rect.shrink(0.5),
            (pal.radius_panel as f32 - 0.5).max(0.0),
            theme::with_alpha(pal.accent, a_tl),
            theme::with_alpha(pal.accent, a_tr),
            theme::with_alpha(pal.highlight, a_br),
            Color32::TRANSPARENT,
        );
    }

    if pal.specular_rim {
        let inset = pal.radius_panel as f32;
        p.line_segment(
            [
                pos2(rect.left() + inset, rect.top() + 0.75),
                pos2(rect.right() - inset, rect.top() + 0.75),
            ],
            Stroke::new(1.0, theme::lerp_color(pal.specular, pal.accent, 0.25)),
        );
    }
    if pal.border_enabled {
        p.rect_stroke(
            rect,
            r,
            Stroke::new(1.0, theme::lerp_color(pal.border, pal.accent, 0.18)),
            StrokeKind::Inside,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_hero_left(
    ui: &mut egui::Ui,
    featured_id: &'static str,
    featured_name: &'static str,
    featured_desc: &'static str,
    selected: &mut SelectedTask,
    duration: &mut RoundDuration,
    rotation: &mut FeaturedTaskRotation,
    next_state: &mut NextState<AppState>,
) {
    ui.spacing_mut().item_spacing.y = 0.0;

    ui.horizontal(|ui| {
        theme::eyebrow(ui, "Featured Scenario", widgets::accent_cyan());
        ui.add_space(10.0);
        if cycle_arrow(ui, Icon::ChevronLeft, "Previous scenario").clicked() {
            rotation.index = rotation.index.wrapping_sub(1);
            rotation.timer = 0.0;
        }
        if cycle_arrow(ui, Icon::ChevronRight, "Next scenario").clicked() {
            rotation.index = rotation.index.wrapping_add(1);
            rotation.timer = 0.0;
        }
    });

    ui.add_space(10.0);
    let title_size = if ui.available_width() < 360.0 { 22.0 } else { 27.0 };
    ui.label(
        RichText::new(featured_name)
            .font(fonts::bold(title_size))
            .color(widgets::text()),
    );
    ui.add_space(5.0);
    ui.add(
        egui::Label::new(
            RichText::new(featured_desc)
                .font(fonts::regular(12.5))
                .color(widgets::text_weak()),
        )
        .truncate(),
    );

    ui.add_space(20.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 8.0);
        let play_resp =
            theme::pill_action(ui, Some(Icon::Play), "Play Now", theme::ButtonTone::Primary, 36.0);
        if play_resp.hovered() {
            rotation.cta_hovered = true;
        }
        if play_resp.clicked() {
            selected.0 = featured_id;
            duration.0 = 60;
            next_state.set(AppState::Countdown);
        }

        let setup_resp = theme::pill_action(
            ui,
            Some(Icon::Clock),
            "Round Setup",
            theme::ButtonTone::Secondary,
            36.0,
        );
        if setup_resp.hovered() {
            rotation.cta_hovered = true;
        }
        if setup_resp.clicked() {
            selected.0 = featured_id;
            next_state.set(AppState::TimeSelect);
        }

        if theme::pill_action(
            ui,
            Some(Icon::Crosshair),
            "Sandbox",
            theme::ButtonTone::Ghost,
            36.0,
        )
        .clicked()
        {
            selected.0 = "sandbox";
            duration.0 = 60;
            next_state.set(AppState::Countdown);
        }
    });
}

fn cycle_arrow(ui: &mut egui::Ui, icon: Icon, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tip);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());
    let p = ui.painter_at(rect);
    p.rect_filled(
        rect,
        CornerRadius::same(theme::RADIUS_PILL),
        theme::lerp_color(theme::capsule_bg(), widgets::surface_hover(), hover),
    );
    p.rect_stroke(
        rect,
        CornerRadius::same(theme::RADIUS_PILL),
        Stroke::new(1.0, theme::lerp_color(widgets::border(), theme::border_hover(), hover)),
        StrokeKind::Inside,
    );
    icons::paint(
        &p,
        icon,
        rect.center(),
        11.0,
        theme::lerp_color(widgets::text_subtle(), widgets::text(), hover),
    );
    resp
}

fn render_hero_telemetry(ui: &mut egui::Ui, best_score: Option<i32>, stats: &DashStats, max_h: f32) {
    let w = ui.available_width().max(180.0);
    let tray_h = (max_h - 8.0).clamp(80.0, 134.0);
    let (outer, _) = ui.allocate_exact_size(vec2(w, max_h), Sense::hover());

    let tray = Rect::from_center_size(outer.center(), vec2(w, tray_h));
    let p = ui.painter_at(tray);
    p.rect_filled(tray, CornerRadius::same(theme::radius_lg()), theme::recess_bg());
    p.rect_stroke(
        tray,
        CornerRadius::same(theme::radius_lg()),
        Stroke::new(1.0, widgets::border()),
        StrokeKind::Inside,
    );

    let pb_str = best_score
        .map(|s| widgets::thousands(s as i64))
        .unwrap_or_else(|| "—".to_string());
    let acc_str = format!("{:.1}%", stats.accuracy_pct());
    let goal_str = format!("{}/{}", stats.hits_today.min(DAILY_GOAL_HITS), DAILY_GOAL_HITS);
    let goal_color = if stats.hits_today >= DAILY_GOAL_HITS {
        widgets::positive()
    } else {
        widgets::text()
    };

    let cols = [
        ("PERSONAL BEST", pb_str, widgets::target_yellow(), "Scenario PB"),
        ("ACCURACY", acc_str, widgets::accent_cyan(), "Session avg"),
        ("DAILY GOAL", goal_str, goal_color, "Targets today"),
    ];

    let col_w = tray.width() / 3.0;
    let val_font = if col_w < 104.0 { 15.5 } else { 19.0 };
    let show_sub = tray.height() >= 96.0;
    for (i, (label, val, val_col, sub)) in cols.iter().enumerate() {
        let cx = tray.left() + col_w * (i as f32 + 0.5);
        if i > 0 {
            let dx = tray.left() + col_w * i as f32;
            p.line_segment(
                [Pos2::new(dx, tray.top() + 16.0), Pos2::new(dx, tray.bottom() - 16.0)],
                Stroke::new(1.0, theme::divider_color()),
            );
        }
        p.text(
            pos2(cx, tray.top() + tray.height() * 0.22),
            Align2::CENTER_CENTER,
            *label,
            fonts::bold(9.0),
            widgets::text_subtle(),
        );
        p.text(
            pos2(cx, tray.top() + tray.height() * if show_sub { 0.52 } else { 0.64 }),
            Align2::CENTER_CENTER,
            val,
            fonts::mono(val_font),
            *val_col,
        );
        if show_sub {
            p.text(
                pos2(cx, tray.bottom() - tray.height() * 0.18),
                Align2::CENTER_CENTER,
                *sub,
                fonts::regular(10.5),
                widgets::text_subtle(),
            );
        }
    }
}
