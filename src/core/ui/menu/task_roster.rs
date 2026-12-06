use std::borrow::Cow;

use bevy::prelude::*;
use bevy_egui::egui::{self, Align2, Color32, Pos2, Rect, Sense, Stroke, Vec2};

use super::components::{self, CardIcon};
use crate::core::round::RoundDuration;
use crate::core::state::AppState;
use crate::core::storage::Scores;
use crate::core::task_api::{SelectedTask, TaskRegistry};
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

/// Short subtitles for the featured modes; other tasks fall back to their description.
const FEATURED: [(&str, &str); 4] = [
    ("multishot_ultimate", "Flicking · Dynamic Targets"),
    ("gridshot", "Speed · Large Targets"),
    ("micro_adjust", "Precision · Micro Adjustments"),
    ("cylinder_micro", "Precision · High Verticality"),
];
const ROW_H: f32 = 50.0;

pub struct TaskRosterParams<'a> {
    pub registry: &'a TaskRegistry,
    pub selected: &'a mut SelectedTask,
    pub duration: &'a mut RoundDuration,
    pub scores: &'a Scores,
    pub search_query: &'a str,
    pub next_state: &'a mut NextState<AppState>,
}

pub fn render_task_roster(ui: &mut egui::Ui, size: Vec2, params: TaskRosterParams) {
    let TaskRosterParams {
        registry,
        selected,
        duration,
        scores,
        search_query,
        next_state,
    } = params;
    widgets::fixed_card(ui, size, |ui| {
        components::card_header(
            ui,
            CardIcon::Clipboard,
            widgets::target_yellow(),
            "Your Tasks",
            None,
            |ui| {
                let link = ui.add(
                    egui::Button::new(
                        egui::RichText::new("View all")
                            .size(12.0)
                            .color(widgets::text_weak()),
                    )
                    .frame(false),
                );
                if link.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    next_state.set(AppState::TaskSelect);
                }
            },
        );
        ui.add_space(6.0);
        column_header(ui);

        let query = search_query.trim();

        // Featured modes first (in order), then any other registered task (zero-copy subtitles).
        let mut rows: Vec<(&'static str, &'static str, &'static str)> =
            Vec::with_capacity(registry.0.len());
        for (id, sub) in FEATURED {
            if let Some(t) = registry.0.iter().find(|t| t.id == id) {
                rows.push((t.id, t.name, sub));
            }
        }
        for t in &registry.0 {
            if !FEATURED.iter().any(|(id, _)| *id == t.id) {
                rows.push((t.id, t.name, t.description));
            }
        }
        if !query.is_empty() {
            rows.retain(|(id, name, sub)| {
                contains_ignore_ascii_case(name, query)
                    || contains_ignore_ascii_case(sub, query)
                    || contains_ignore_ascii_case(id, query)
            });
        }

        let mut clicked: Option<&'static str> = None;
        egui::ScrollArea::vertical()
            .id_salt("dashboard_task_roster_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if rows.is_empty() {
                    ui.add_space(18.0);
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            egui::RichText::new("No matching tasks")
                                .size(12.5)
                                .color(widgets::text_weak()),
                        );
                    });
                }
                for (id, name, sub) in &rows {
                    let best = scores
                        .tasks
                        .get(*id)
                        .and_then(|t| t.best.values().map(|b| b.score).max());
                    if task_row(ui, name, sub, best, selected.0 == *id) {
                        clicked = Some(*id);
                    }
                }
            });

        if let Some(id) = clicked {
            selected.0 = id;
            duration.0 = 60;
            next_state.set(AppState::Countdown);
        }
    });
}

fn column_header(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, egui::CornerRadius::same(6), widgets::surface_2());
    let font = fonts::bold(10.0);
    p.text(
        Pos2::new(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        "SCENARIO",
        font.clone(),
        widgets::text_subtle(),
    );
    p.text(
        Pos2::new(rect.right() - 48.0, rect.center().y),
        Align2::RIGHT_CENTER,
        "HIGH SCORE",
        font,
        widgets::text_subtle(),
    );
}

fn task_row(ui: &mut egui::Ui, name: &str, sub: &str, best: Option<i32>, selected: bool) -> bool {
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), ROW_H), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(response.id, response.hovered());
    let p = ui.painter_at(rect);

    let bg = if selected {
        theme::lerp_color(
            theme::with_alpha(widgets::accent_cyan(), 22),
            widgets::surface_hover(),
            hover * 0.4,
        )
    } else {
        theme::lerp_color(Color32::TRANSPARENT, widgets::surface_hover(), hover * 0.85)
    };
    if bg.a() > 0 {
        p.rect_filled(
            rect.shrink2(Vec2::new(0.0, 2.0)),
            egui::CornerRadius::same(theme::radius_md()),
            bg,
        );
    }
    if selected {
        p.rect_filled(
            Rect::from_min_size(
                rect.left_top() + Vec2::new(2.0, 11.0),
                Vec2::new(3.0, ROW_H - 22.0),
            ),
            egui::CornerRadius::same(2),
            widgets::accent_cyan(),
        );
    } else if hover < 0.15 {
        p.line_segment(
            [rect.left_bottom(), rect.right_bottom()],
            Stroke::new(1.0, theme::divider_color()),
        );
    }

    let text_right = (rect.right() - 120.0).max(rect.min.x + 20.0);
    let text_clip = Rect::from_min_max(rect.min, Pos2::new(text_right, rect.bottom()));
    let tp = ui.painter_at(text_clip);
    tp.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 17.0),
        Align2::LEFT_CENTER,
        name,
        if selected { fonts::bold(13.5) } else { fonts::medium(13.5) },
        widgets::text(),
    );
    tp.text(
        Pos2::new(rect.left() + 12.0, rect.top() + 34.0),
        Align2::LEFT_CENTER,
        sub,
        fonts::regular(11.0),
        widgets::text_subtle(),
    );

    let (score, color): (Cow<'static, str>, Color32) = match best {
        Some(s) => (Cow::Owned(widgets::thousands(s as i64)), widgets::text()),
        None => (Cow::Borrowed("—"), widgets::text_subtle()),
    };
    p.text(
        Pos2::new(rect.right() - 48.0, rect.center().y),
        Align2::RIGHT_CENTER,
        score.as_ref(),
        fonts::mono(13.0),
        color,
    );

    // Animated Heronite circular play button (lifts to crisp white on hover)
    let c = Pos2::new(rect.right() - 20.0, rect.center().y);
    let disc = theme::lerp_color(widgets::surface_2(), theme::play_fill(), hover);
    let glyph = theme::lerp_color(widgets::accent_cyan(), theme::play_text(), hover);
    p.circle_filled(c, 12.5, disc);
    icons::paint(&p, Icon::Play, c + Vec2::new(0.5, 0.0), 12.0, glyph);

    response.clicked()
}

pub(super) fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    let n = needle.as_bytes();
    if n.is_empty() {
        return true;
    }
    haystack
        .as_bytes()
        .windows(n.len())
        .any(|w| w.eq_ignore_ascii_case(n))
}
