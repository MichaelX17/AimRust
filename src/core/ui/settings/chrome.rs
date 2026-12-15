//! Panorama Settings chrome: top title header, primary category tab bar with
//! inline search, secondary section anchor strip, and sticky bottom action bar.

use bevy_egui::egui::{
    self, Align, Color32, CornerRadius, Id, Layout, RichText, Sense, Stroke, StrokeKind, pos2,
    vec2,
};

use crate::core::config::Settings;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme};

use super::state::{SettingsTab, SettingsUiState, count_changed_settings};

/// Top header band: bold uppercase title + live sync/unsaved status pill + optional Back/Resume.
pub fn render_header_bar(
    ui: &mut egui::Ui,
    state: &SettingsUiState,
    committed: &Settings,
    title: &str,
    modal_actions: Option<(&mut bool, &mut bool)>,
) {
    let pal = theme::palette();
    let changed = count_changed_settings(&state.draft, committed);
    let pad_x = if ui.available_width() < 640.0 { 16.0 } else { 28.0 };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(vec2(pad_x, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    inner.set_clip_rect(ui.clip_rect().intersect(rect));
    inner.label(RichText::new(title).font(fonts::bold(19.5)).color(pal.text));
    inner.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        if let Some((back, resume)) = modal_actions {
            if theme::pill_action(ui, Some(Icon::Play), "Resume", theme::ButtonTone::Primary, 30.0).clicked() {
                *resume = true;
            }
            if theme::pill_action(ui, Some(Icon::Close), "Back", theme::ButtonTone::Secondary, 30.0).clicked() {
                *back = true;
            }
        }
        render_status_badge(ui, changed);
    });
    paint_hairline(ui.painter(), rect.left(), rect.right(), rect.bottom() - 0.5, pal.divider);
}

/// Primary category tab strip (`Video  Audio  Game  Mouse / Aim  Crosshair  Targets  Gun`) + inline `Search`.
pub fn render_primary_nav(ui: &mut egui::Ui, state: &mut SettingsUiState) {
    let pal = theme::palette();
    let avail_w = ui.available_width();
    let pad_x = if avail_w < 640.0 { 16.0 } else { 28.0 };
    let narrow = avail_w < 780.0;
    let bar_h = if narrow { 82.0 } else { 48.0 };

    let (rect, _) = ui.allocate_exact_size(vec2(avail_w, bar_h), Sense::hover());
    let content_rect = rect.shrink2(vec2(pad_x, 0.0));

    if narrow {
        let top_rect = egui::Rect::from_min_size(
            content_rect.min,
            vec2(content_rect.width(), 42.0),
        );
        let mut tabs_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(top_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        tabs_ui.set_clip_rect(ui.clip_rect().intersect(rect));
        render_tab_buttons(&mut tabs_ui, state, top_rect.bottom(), true);

        let search_rect = egui::Rect::from_min_size(
            pos2(content_rect.left(), top_rect.bottom() + 2.0),
            vec2(content_rect.width(), 34.0),
        );
        let mut search_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(search_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        search_ui.set_clip_rect(ui.clip_rect().intersect(rect));
        render_inline_search(&mut search_ui, &mut state.search_query, content_rect.width());
    } else {
        let mut bar_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(content_rect)
                .layout(Layout::left_to_right(Align::Center)),
        );
        bar_ui.set_clip_rect(ui.clip_rect().intersect(rect));
        render_tab_buttons(&mut bar_ui, state, rect.bottom(), false);

        bar_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let search_w = ui.available_width().clamp(150.0, 220.0);
            render_inline_search(ui, &mut state.search_query, search_w);
        });
    }

    paint_hairline(ui.painter(), rect.left(), rect.right(), rect.bottom() - 0.5, pal.divider);
}

fn render_tab_buttons(
    ui: &mut egui::Ui,
    state: &mut SettingsUiState,
    underline_y: f32,
    compact: bool,
) {
    let pal = theme::palette();
    let searching = !state.search_query.trim().is_empty();
    ui.spacing_mut().item_spacing.x = if compact { 10.0 } else { 18.0 };

    for tab in SettingsTab::ALL {
        let active = !searching && state.active_tab == tab;
        let font = if active {
            fonts::bold(if compact { 13.0 } else { 14.0 })
        } else {
            fonts::medium(if compact { 13.0 } else { 14.0 })
        };
        let galley = ui
            .painter()
            .layout_no_wrap(tab.label().to_owned(), font, Color32::PLACEHOLDER);
        let tab_w = galley.size().x + 8.0;
        let (tab_rect, resp) = ui.allocate_exact_size(vec2(tab_w, 38.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);

        let hover = ui
            .ctx()
            .animate_bool_responsive(Id::new(("pan_tab_hover", tab)), resp.hovered());
        let active_t = ui
            .ctx()
            .animate_bool_responsive(Id::new(("pan_tab_active", tab)), active);

        let fg = if active {
            pal.text
        } else {
            theme::lerp_color(pal.text_weak, pal.text, hover * 0.85)
        };

        let p = ui.painter();
        p.galley(
            pos2(
                tab_rect.center().x - galley.size().x * 0.5,
                tab_rect.center().y - galley.size().y * 0.5,
            ),
            galley,
            fg,
        );

        // Crisp Panorama animated bottom underline bar
        if active_t > 0.01 {
            let half = (tab_rect.width() * 0.5) * active_t;
            let cx = tab_rect.center().x;
            let bar = egui::Rect::from_min_max(
                pos2(cx - half, underline_y - 3.0),
                pos2(cx + half, underline_y - 0.5),
            );
            let bar_col = if pal.dark_mode {
                theme::lerp_color(pal.accent, Color32::WHITE, 0.35)
            } else {
                pal.accent
            };
            p.rect_filled(bar, CornerRadius::same(1), bar_col);
        } else if hover > 0.05 {
            let half = (tab_rect.width() * 0.35) * hover;
            let cx = tab_rect.center().x;
            let bar = egui::Rect::from_min_max(
                pos2(cx - half, underline_y - 2.5),
                pos2(cx + half, underline_y - 0.5),
            );
            p.rect_filled(
                bar,
                CornerRadius::same(1),
                theme::with_alpha(pal.text_subtle, (hover * 110.0).round() as u8),
            );
        }

        if resp.clicked() {
            state.select_tab(tab);
        }
    }
}

fn render_inline_search(ui: &mut egui::Ui, query: &mut String, width: f32) {
    let pal = theme::palette();
    let search_id = Id::new("settings_panorama_search");
    let (rect, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());

    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(vec2(8.0, 4.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    inner.set_clip_rect(ui.clip_rect().intersect(rect));
    inner.spacing_mut().item_spacing.x = 6.0;

    let has_text = !query.is_empty();
    let focused = ui.ctx().memory(|m| m.has_focus(search_id));
    let hovered = ui
        .ctx()
        .pointer_hover_pos()
        .is_some_and(|p| rect.contains(p));
    let active_t = ui
        .ctx()
        .animate_bool_responsive(search_id.with("glow"), focused || hovered || has_text);

    // Subtle frosted underline / pill backdrop on hover or focus
    let p = ui.painter();
    if active_t > 0.01 {
        let bg_a = if focused { 180.0 } else { active_t * 115.0 };
        p.rect_filled(
            rect,
            CornerRadius::same(pal.radius_sm.min(6)),
            theme::with_alpha(pal.surface_2, bg_a.round() as u8),
        );
        let border_col = if focused {
            pal.accent
        } else {
            theme::with_alpha(pal.border_hover, (active_t * 170.0).round() as u8)
        };
        p.rect_stroke(
            rect,
            CornerRadius::same(pal.radius_sm.min(6)),
            Stroke::new(1.0, border_col),
            StrokeKind::Inside,
        );
    }

    let icon_col = if focused || has_text {
        pal.accent
    } else {
        theme::lerp_color(pal.text_subtle, pal.text_weak, active_t)
    };
    icons::widget(&mut inner, Icon::Search, 14.0, icon_col);

    let text_w = (inner.available_width() - if has_text { 20.0 } else { 2.0 }).max(48.0);
    inner.add_sized(
        vec2(text_w, 22.0),
        egui::TextEdit::singleline(query)
            .id(search_id)
            .frame(egui::Frame::NONE)
            .hint_text(
                RichText::new("Search")
                    .font(fonts::regular(13.0))
                    .color(pal.text_subtle),
            )
            .font(fonts::regular(13.0))
            .text_color(pal.text),
    );

    if has_text {
        let (clr_rect, clr_resp) = inner.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
        let clr_resp = clr_resp
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text("Clear search");
        let clr_col = if clr_resp.hovered() {
            pal.text
        } else {
            pal.text_subtle
        };
        icons::paint(inner.painter(), Icon::Close, clr_rect.center(), 11.0, clr_col);
        if clr_resp.clicked() {
            query.clear();
        }
    }
}

/// Sticky bottom Panorama footer bar: left hint/summary + right-aligned
/// `RESET DEFAULTS`, `DISCARD CHANGES`, `APPLY CHANGES`.
pub fn render_footer_bar(
    ui: &mut egui::Ui,
    state: &mut SettingsUiState,
    committed: &mut Settings,
) {
    let pal = theme::palette();
    let avail_w = ui.available_width();
    let pad_x = if avail_w < 640.0 { 16.0 } else { 28.0 };
    let is_dirty = state.is_dirty(committed);
    let changed = if is_dirty {
        count_changed_settings(&state.draft, committed)
    } else {
        0
    };

    let (rect, _) = ui.allocate_exact_size(vec2(avail_w, 54.0), Sense::hover());
    let bar_bg = if pal.dark_mode {
        theme::with_alpha(pal.recess_bg, 165)
    } else {
        theme::with_alpha(pal.surface_2, 165)
    };
    let bottom_cr = CornerRadius {
        nw: 0,
        ne: 0,
        sw: pal.radius_panel,
        se: pal.radius_panel,
    };
    ui.painter().rect_filled(rect, bottom_cr, bar_bg);
    paint_hairline(ui.painter(), rect.left(), rect.right(), rect.top() + 0.5, pal.divider);

    let mut inner = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect.shrink2(vec2(pad_x, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    inner.set_clip_rect(ui.clip_rect().intersect(rect));

    // Left status hint (hidden on very narrow viewports so buttons stay uncluttered)
    if avail_w >= 660.0 {
        let (dot_col, msg) = if is_dirty {
            let plural = if changed == 1 { "change" } else { "changes" };
            (
                pal.highlight,
                format!("{changed} pending {plural} — click Apply Changes to save"),
            )
        } else {
            (pal.positive, "All changes applied and saved".to_owned())
        };
        let (dot_rect, _) = inner.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
        inner
            .painter()
            .circle_filled(dot_rect.center(), 3.2, dot_col);
        inner.add_space(4.0);
        inner.label(
            RichText::new(msg)
                .font(fonts::regular(12.0))
                .color(if is_dirty { pal.text_weak } else { pal.text_subtle }),
        );
    }

    // Right-aligned CS:GO Panorama footer actions
    inner.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 10.0;

        // 1. APPLY CHANGES (rightmost)
        if footer_action_button(
            ui,
            "pan_apply_btn",
            if is_dirty { Some(Icon::Check) } else { None },
            "APPLY CHANGES",
            is_dirty,
            FooterTone::Primary,
        )
        .clicked()
            && is_dirty
        {
            state.apply(committed);
        }

        // 2. DISCARD CHANGES
        if footer_action_button(
            ui,
            "pan_discard_btn",
            None,
            "DISCARD CHANGES",
            is_dirty,
            FooterTone::Subtle,
        )
        .clicked()
            && is_dirty
        {
            state.discard(committed);
        }

        // 3. RESET DEFAULTS
        if footer_action_button(
            ui,
            "pan_reset_btn",
            Some(Icon::Refresh),
            "RESET DEFAULTS",
            true,
            FooterTone::Ghost,
        )
        .on_hover_text("Restore default game settings (click Apply Changes to save)")
        .clicked()
        {
            state.reset_draft_to_defaults();
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum FooterTone {
    Primary,
    Subtle,
    Ghost,
}

fn footer_action_button(
    ui: &mut egui::Ui,
    id_salt: &str,
    icon: Option<Icon>,
    label: &str,
    enabled: bool,
    tone: FooterTone,
) -> egui::Response {
    let pal = theme::palette();
    let font = fonts::bold(11.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let icon_w = if icon.is_some() { 19.0 } else { 0.0 };
    let pad_x = if tone == FooterTone::Primary && enabled {
        15.0
    } else {
        11.0
    };
    let desired = vec2((galley.size().x + icon_w + pad_x * 2.0).ceil(), 32.0);

    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, mut resp) = ui.allocate_exact_size(desired, sense);
    if enabled {
        resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    }

    let hover = if enabled {
        ui.ctx()
            .animate_bool_responsive(Id::new(id_salt), resp.hovered())
    } else {
        0.0
    };

    let (fill, border, fg) = if !enabled {
        (
            Color32::TRANSPARENT,
            Color32::TRANSPARENT,
            theme::with_alpha(pal.text_subtle, 120),
        )
    } else {
        match tone {
            FooterTone::Primary => (
                theme::lerp_color(pal.accent, pal.accent_glow, hover),
                Color32::TRANSPARENT,
                pal.on_accent,
            ),
            FooterTone::Subtle => (
                theme::lerp_color(Color32::TRANSPARENT, pal.surface_hover, hover),
                theme::lerp_color(pal.border, pal.border_hover, hover),
                theme::lerp_color(pal.text_weak, pal.text, hover),
            ),
            FooterTone::Ghost => (
                theme::lerp_color(Color32::TRANSPARENT, pal.surface_hover, hover),
                Color32::TRANSPARENT,
                theme::lerp_color(pal.text_weak, pal.text, hover),
            ),
        }
    };

    let cr = CornerRadius::same(pal.radius_sm.min(6));
    let p = ui.painter();
    if fill.a() > 0 {
        p.rect_filled(rect, cr, fill);
    }
    if border.a() > 0 {
        p.rect_stroke(rect, cr, Stroke::new(1.0, border), StrokeKind::Inside);
    }

    let content_w = galley.size().x + icon_w;
    let mut x = rect.center().x - content_w * 0.5;
    if let Some(ic) = icon {
        icons::paint(p, ic, pos2(x + 6.5, rect.center().y), 13.0, fg);
        x += icon_w;
    }
    p.galley(pos2(x, rect.center().y - galley.size().y * 0.5), galley, fg);
    resp
}

fn render_status_badge(ui: &mut egui::Ui, changed: usize) {
    let pal = theme::palette();
    let (label, color) = if changed > 0 {
        (format!("{changed} UNSAVED"), pal.highlight)
    } else {
        ("SYNCED".to_owned(), pal.positive)
    };
    let font = fonts::bold(10.5);
    let galley = ui
        .painter()
        .layout_no_wrap(label, font, Color32::PLACEHOLDER);
    let w = galley.size().x + 28.0;
    let (rect, _) = ui.allocate_exact_size(vec2(w, 24.0), Sense::hover());

    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(12), theme::with_alpha(color, 24));
    p.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0, theme::with_alpha(color, 72)),
        StrokeKind::Inside,
    );
    let dot_c = pos2(rect.left() + 11.0, rect.center().y);
    p.circle_filled(dot_c, 3.0, color);
    p.galley(
        pos2(rect.left() + 19.0, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
}

fn paint_hairline(painter: &egui::Painter, left: f32, right: f32, y: f32, col: Color32) {
    painter.line_segment([pos2(left, y), pos2(right, y)], Stroke::new(1.0, col));
}
