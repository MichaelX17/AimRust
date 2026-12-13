//! Raycast / Linear-style Command Palette (`Ctrl+K`) for AimRust.
//!
//! Lets the player fuzzy-search any registered scenario to launch it immediately,
//! open the Training Room (Sandbox), jump to Settings, Leaderboard, or Scenarios.

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Key, Margin, Rect, RichText, Sense, Stroke, StrokeKind,
    pos2, vec2,
};
use bevy_egui::EguiContexts;

use crate::core::round::RoundDuration;
use crate::core::state::AppState;
use crate::core::task_api::{SelectedTask, TaskRegistry};
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::menu::sidebar::{self, NavTab};
use crate::core::ui::{fonts, theme, widgets};

#[derive(Resource, Default)]
pub struct CommandPalette {
    pub open: bool,
    pub query: String,
    pub selected: usize,
    pub just_opened: bool,
    cached_task_count: usize,
    items: Vec<PaletteItem>,
}

impl CommandPalette {
    pub fn open_now(&mut self) {
        self.open = true;
        self.query.clear();
        self.selected = 0;
        self.just_opened = true;
    }

    pub fn toggle(&mut self) {
        if self.open {
            self.close();
        } else {
            self.open_now();
        }
    }

    pub fn close(&mut self) {
        self.open = false;
        self.query.clear();
    }
}

#[derive(Clone, Copy)]
enum PaletteAction {
    LaunchTask(&'static str),
    GoState(AppState, Option<NavTab>),
}

#[derive(Clone, Copy)]
struct PaletteItem {
    icon: Icon,
    title: &'static str,
    subtitle: &'static str,
    shortcut: Option<&'static str>,
    action: PaletteAction,
}

pub fn close_palette(mut palette: ResMut<CommandPalette>) {
    palette.close();
}

#[allow(clippy::too_many_arguments)]
pub fn palette_ui(
    mut contexts: EguiContexts,
    windows: Query<&Window, With<PrimaryWindow>>,
    registry: Res<TaskRegistry>,
    mut selected: ResMut<SelectedTask>,
    mut duration: ResMut<RoundDuration>,
    mut palette: ResMut<CommandPalette>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let Ok(ctx) = contexts.ctx_mut() else { return; };
    let Ok(window) = windows.single() else { return; };

    // Toggle on Ctrl+K / Cmd+K or sidebar trigger
    let triggered_shortcut = ctx.input(|i| i.modifiers.command && i.key_pressed(Key::K));
    let triggered_sidebar = ctx.data_mut(|d| {
        let key = egui::Id::new("open_command_palette_req");
        let v = d.get_temp::<bool>(key).unwrap_or(false);
        if v {
            d.insert_temp(key, false);
        }
        v
    });
    if triggered_shortcut {
        palette.toggle();
    } else if triggered_sidebar {
        palette.open_now();
    }

    if !palette.open {
        return;
    }

    let size = crate::core::ui::page_size(ctx, window);
    let screen = Rect::from_min_size(egui::Pos2::ZERO, size);

    if palette.items.is_empty() || palette.cached_task_count != registry.0.len() {
        palette.items = build_items(&registry);
        palette.cached_task_count = registry.0.len();
    }
    let q = palette.query.trim();
    let visible_indices: Vec<usize> = palette
        .items
        .iter()
        .enumerate()
        .filter_map(|(i, it)| {
            if q.is_empty()
                || contains_ignore_ascii_case(it.title, q)
                || contains_ignore_ascii_case(it.subtitle, q)
            {
                Some(i)
            } else {
                None
            }
        })
        .collect();
    if palette.selected >= visible_indices.len() {
        palette.selected = visible_indices.len().saturating_sub(1);
    }

    let (esc, up, down, enter) = ctx.input(|i| {
        (
            i.key_pressed(Key::Escape),
            i.key_pressed(Key::ArrowUp),
            i.key_pressed(Key::ArrowDown),
            i.key_pressed(Key::Enter),
        )
    });
    if esc {
        palette.close();
        return;
    }
    if up && !visible_indices.is_empty() {
        palette.selected = palette.selected.saturating_sub(1);
    }
    if down && !visible_indices.is_empty() {
        palette.selected = (palette.selected + 1).min(visible_indices.len() - 1);
    }

    let mut chosen: Option<PaletteAction> = if enter {
        visible_indices
            .get(palette.selected)
            .and_then(|&idx| palette.items.get(idx))
            .map(|it| it.action)
    } else {
        None
    };

    // Dimmed obsidian backdrop
    let backdrop = egui::Area::new(egui::Id::new("cmd_palette_backdrop"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter()
                .rect_filled(rect, CornerRadius::ZERO, theme::backdrop());
            resp
        });
    if backdrop.inner.clicked() {
        palette.close();
        return;
    }

    let card_w = (screen.width() - 48.0).clamp(320.0, 560.0);
    let top_y = screen.top() + (screen.height() * 0.14).clamp(48.0, 120.0);
    let card_pos = pos2(screen.center().x - card_w * 0.5, top_y);

    let pal = theme::palette();
    egui::Area::new(egui::Id::new("cmd_palette_card"))
        .order(egui::Order::Tooltip)
        .fixed_pos(card_pos)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(pal.surface)
                .stroke(if pal.border_enabled {
                    Stroke::new(1.0, pal.border_hover)
                } else {
                    Stroke::NONE
                })
                .corner_radius(CornerRadius::same(16))
                .inner_margin(Margin::same(0))
                .shadow(egui::epaint::Shadow {
                    offset: [0, 16],
                    blur: 40,
                    spread: 0,
                    color: Color32::from_black_alpha(175),
                })
                .show(ui, |ui| {
                    ui.set_width(card_w);

                    // Search bar row
                    egui::Frame::NONE
                        .inner_margin(Margin::symmetric(16, 14))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                icons::widget(ui, Icon::Search, 17.0, widgets::text_subtle());
                                ui.add_space(6.0);
                                let edit = ui.add_sized(
                                    [ui.available_width() - 46.0, 26.0],
                                    egui::TextEdit::singleline(&mut palette.query)
                                        .frame(egui::Frame::NONE)
                                        .font(fonts::regular(15.0))
                                        .hint_text(
                                            RichText::new("Launch a scenario or jump to a view…")
                                                .font(fonts::regular(14.5))
                                                .color(widgets::text_subtle()),
                                        ),
                                );
                                if palette.just_opened {
                                    edit.request_focus();
                                    palette.just_opened = false;
                                }
                                if edit.changed() {
                                    palette.selected = 0;
                                }
                                theme::keycap(ui, "Esc");
                            });
                        });

                    theme::divider(ui);

                    let max_h = (screen.height() * 0.50).clamp(180.0, 360.0);
                    egui::ScrollArea::vertical()
                        .id_salt("cmd_palette_results")
                        .max_height(max_h)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            egui::Frame::NONE
                                .inner_margin(Margin::same(8))
                                .show(ui, |ui| {
                                    if visible_indices.is_empty() {
                                        ui.add_space(22.0);
                                        ui.vertical_centered(|ui| {
                                            ui.label(
                                                RichText::new("No matching scenarios or commands")
                                                    .font(fonts::regular(13.0))
                                                    .color(widgets::text_subtle()),
                                            );
                                        });
                                        ui.add_space(22.0);
                                        return;
                                    }

                                    for (vis_idx, &item_idx) in visible_indices.iter().enumerate() {
                                        let item = palette.items[item_idx];
                                        let is_sel = vis_idx == palette.selected;
                                        let row_w = ui.available_width();
                                        let (rect, resp) = ui
                                            .allocate_exact_size(vec2(row_w, 44.0), Sense::click());
                                        let resp =
                                            resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                                        if resp.hovered() {
                                            palette.selected = vis_idx;
                                        }

                                        if is_sel {
                                            ui.painter().rect_filled(
                                                rect,
                                                CornerRadius::same(theme::radius_md()),
                                                theme::with_alpha(widgets::accent_cyan(), 28),
                                            );
                                            ui.painter().rect_stroke(
                                                rect,
                                                CornerRadius::same(theme::radius_md()),
                                                Stroke::new(
                                                    1.0,
                                                    theme::with_alpha(widgets::accent_cyan(), 95),
                                                ),
                                                StrokeKind::Inside,
                                            );
                                        }

                                        let icon_col = if is_sel {
                                            widgets::accent_cyan()
                                        } else {
                                            widgets::text_weak()
                                        };
                                        icons::paint(
                                            ui.painter(),
                                            item.icon,
                                            pos2(rect.left() + 20.0, rect.center().y),
                                            16.0,
                                            icon_col,
                                        );
                                        ui.painter().text(
                                            pos2(rect.left() + 42.0, rect.center().y - 7.0),
                                            Align2::LEFT_CENTER,
                                            item.title,
                                            fonts::medium(13.5),
                                            widgets::text(),
                                        );
                                        ui.painter().text(
                                            pos2(rect.left() + 42.0, rect.center().y + 8.5),
                                            Align2::LEFT_CENTER,
                                            item.subtitle,
                                            fonts::regular(11.0),
                                            widgets::text_subtle(),
                                        );

                                        if let Some(sc) = item.shortcut {
                                            let g = ui.painter().layout_no_wrap(
                                                sc.to_owned(),
                                                fonts::mono(10.0),
                                                widgets::text_weak(),
                                            );
                                            let pill = Rect::from_center_size(
                                                pos2(
                                                    rect.right() - 14.0 - g.size().x * 0.5,
                                                    rect.center().y,
                                                ),
                                                vec2(g.size().x + 12.0, 20.0),
                                            );
                                            theme::paint_keycap(
                                                ui.painter_at(pill),
                                                pill,
                                                sc,
                                                widgets::surface_2(),
                                                widgets::text_weak(),
                                                true,
                                            );
                                        }

                                        if resp.clicked() {
                                            chosen = Some(item.action);
                                        }
                                    }
                                });
                        });
                });
        });

    if let Some(action) = chosen {
        palette.close();
        match action {
            PaletteAction::LaunchTask(id) => {
                selected.0 = id;
                duration.0 = 60;
                next_state.set(AppState::Countdown);
            }
            PaletteAction::GoState(state, tab) => {
                if let Some(t) = tab {
                    sidebar::set_dashboard_tab(ctx, t);
                }
                next_state.set(state);
            }
        }
    }
}

fn build_items(registry: &TaskRegistry) -> Vec<PaletteItem> {
    let mut items = Vec::with_capacity(registry.0.len() + 5);
    for t in &registry.0 {
        items.push(PaletteItem {
            icon: if t.id == "sandbox" {
                Icon::Crosshair
            } else {
                Icon::Play
            },
            title: t.name,
            subtitle: t.description,
            shortcut: Some("Enter"),
            action: PaletteAction::LaunchTask(t.id),
        });
    }
    items.push(PaletteItem {
        icon: Icon::Dashboard,
        title: "Dashboard",
        subtitle: "Performance analytics, trends, and quick play",
        shortcut: None,
        action: PaletteAction::GoState(AppState::Menu, Some(NavTab::Dashboard)),
    });
    items.push(PaletteItem {
        icon: Icon::Crosshair,
        title: "All Scenarios",
        subtitle: "Browse Click, Tracking, and Sniper scenarios",
        shortcut: None,
        action: PaletteAction::GoState(AppState::TaskSelect, None),
    });
    items.push(PaletteItem {
        icon: Icon::Sparkles,
        title: "Adaptive Sensitivity Finder",
        subtitle: "Find your optimal cm/360° via blinded flick, tracking & precision drills",
        shortcut: None,
        action: PaletteAction::GoState(AppState::SensFinderSetup, None),
    });
    items.push(PaletteItem {
        icon: Icon::Trophy,
        title: "Leaderboard",
        subtitle: "Personal best high scores across every task",
        shortcut: None,
        action: PaletteAction::GoState(AppState::Menu, Some(NavTab::Leaderboard)),
    });
    items.push(PaletteItem {
        icon: Icon::Palette,
        title: "Appearance",
        subtitle: "Dark & Light themes, custom colors, corners & glass detail",
        shortcut: None,
        action: PaletteAction::GoState(AppState::Appearance, None),
    });
    items.push(PaletteItem {
        icon: Icon::Sliders,
        title: "Settings",
        subtitle: "Aim sensitivity, crosshair, audio, video & 3D arena colors",
        shortcut: None,
        action: PaletteAction::GoState(AppState::Settings, None),
    });
    items
}

fn contains_ignore_ascii_case(haystack: &str, needle: &str) -> bool {
    let n = needle.as_bytes();
    if n.is_empty() {
        return true;
    }
    haystack
        .as_bytes()
        .windows(n.len())
        .any(|w| w.eq_ignore_ascii_case(n))
}
