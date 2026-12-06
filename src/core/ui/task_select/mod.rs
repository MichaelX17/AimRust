use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::EguiContexts;
use bevy_egui::egui::{
    self, Align, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Vec2, vec2,
};

use crate::core::state::AppState;
use crate::core::storage::Scores;
use crate::core::task_api::{ScoringMode, SelectedTask, TaskInfo, TaskRegistry};
use crate::core::ui::menu::sidebar::NavTab;
use crate::core::ui::{fonts, theme, widgets};

pub mod card;
use card::render_task_card;

const CARD_GAP: f32 = 16.0;
const CARD_HEIGHT: f32 = 140.0;

#[derive(SystemParam)]
pub struct TaskSelectData<'w, 's> {
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    registry: Res<'w, TaskRegistry>,
    selected: ResMut<'w, SelectedTask>,
    scores: Res<'w, Scores>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum FilterTab {
    #[default]
    All,
    Click,
    Tracking,
    Sniper,
}

pub fn task_select_ui(
    mut contexts: EguiContexts,
    data: TaskSelectData,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
    mut filter: Local<FilterTab>,
) {
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let TaskSelectData {
        windows,
        registry,
        mut selected,
        scores,
    } = data;
    let Ok(window) = windows.single() else {
        return;
    };
    let size = crate::core::ui::page_size(ctx, window);
    let active_filter = &mut *filter;

    theme::launcher_shell(
        ctx,
        "task_select_screen",
        size,
        NavTab::PlayTasks,
        &mut next_state,
        &mut exit,
        |content_ui, content_width, next_state| {
            render_top_header(content_ui, active_filter, registry.0.len());
            content_ui.add_space(18.0);

            let filtered_tasks: Vec<&TaskInfo> = registry
                .0
                .iter()
                .filter(|t| match *active_filter {
                    FilterTab::All => true,
                    FilterTab::Click => t.scoring == ScoringMode::Click && !t.is_sniper_mode,
                    FilterTab::Tracking => t.scoring == ScoringMode::Tracking,
                    FilterTab::Sniper => t.is_sniper_mode,
                })
                .collect();

            let cols = if content_width >= 1020.0 {
                3
            } else if content_width >= 600.0 {
                2
            } else {
                1
            };
            let card_w =
                ((content_width - CARD_GAP * (cols - 1) as f32) / cols as f32).max(180.0);
            let card_size = Vec2::new(card_w, CARD_HEIGHT);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(content_ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(CARD_GAP, CARD_GAP);

                    for chunk in filtered_tasks.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = CARD_GAP;
                            for task in chunk {
                                let is_chosen = selected.0 == task.id;
                                if render_task_card(
                                    ui,
                                    task,
                                    is_chosen,
                                    &scores,
                                    widgets::accent_cyan(),
                                    card_size,
                                ) {
                                    selected.0 = task.id;
                                    next_state.set(AppState::TimeSelect);
                                }
                            }
                        });
                    }
                    ui.add_space(18.0);
                });
        },
    );
}

fn render_top_header(ui: &mut egui::Ui, active_filter: &mut FilterTab, total_count: usize) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            theme::eyebrow(ui, "Training Library", widgets::accent_cyan());
            ui.add_space(2.0);
            ui.label(
                RichText::new("Scenarios")
                    .font(fonts::bold(26.0))
                    .color(widgets::text()),
            );
            ui.label(
                RichText::new(format!("{total_count} aim scenarios ready to launch"))
                    .font(fonts::regular(12.5))
                    .color(widgets::text_subtle()),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            egui::Frame::new()
                .fill(theme::capsule_bg())
                .stroke(Stroke::new(1.0, widgets::border()))
                .corner_radius(CornerRadius::same(theme::RADIUS_PILL))
                .inner_margin(Margin::same(3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        for (label, tab) in [
                            ("All", FilterTab::All),
                            ("Clicking", FilterTab::Click),
                            ("Tracking", FilterTab::Tracking),
                            ("Sniper", FilterTab::Sniper),
                        ] {
                            render_segment(ui, label, tab, active_filter);
                        }
                    });
                });
        });
    });
}

fn render_segment(ui: &mut egui::Ui, label: &str, tab: FilterTab, active_tab: &mut FilterTab) {
    let active = *active_tab == tab;
    let font = if active {
        fonts::bold(12.0)
    } else {
        fonts::medium(12.0)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let desired = vec2(galley.size().x + 24.0, 30.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = if active {
        widgets::accent_cyan()
    } else {
        theme::lerp_color(Color32::TRANSPARENT, widgets::surface_hover(), hover)
    };
    let fg = if active {
        theme::on_accent()
    } else {
        theme::lerp_color(widgets::text_weak(), widgets::text(), hover)
    };

    let p = ui.painter_at(rect);
    if fill.a() > 0 {
        p.rect_filled(rect, CornerRadius::same(theme::RADIUS_PILL), fill);
    }
    p.galley(
        egui::pos2(
            rect.center().x - galley.size().x * 0.5,
            rect.center().y - galley.size().y * 0.5,
        ),
        galley,
        fg,
    );

    if resp.clicked() {
        *active_tab = tab;
    }
}
