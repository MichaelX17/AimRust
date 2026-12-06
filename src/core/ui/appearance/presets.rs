//! Theme Mode (Dark / Light) hero selector and Curated Theme Preset cards.

use bevy_egui::egui::{
    self, Align2, Color32, CornerRadius, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2,
    vec2,
};

use super::section_card;
use crate::core::config::{AppearanceCfg, ThemeMode};
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::theme_palette::{PRESETS, ThemePreset, UiPalette};
use crate::core::ui::{fonts, theme, widgets};

pub fn render_theme_presets_card(ui: &mut egui::Ui, width: f32, draft: &mut AppearanceCfg) {
    section_card(
        ui,
        width,
        Icon::Sparkles,
        widgets::accent_cyan(),
        "Theme & Presets",
        "Switch between Dark and Light mode or apply a curated visual style in one click",
        |ui| {
            // 1. Dark / Light Mode Hero Segmented Cards
            let inner_w = ui.available_width();
            let gap = 12.0;
            let mode_w = ((inner_w - gap) * 0.5).max(120.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                if mode_card(
                    ui,
                    mode_w,
                    Icon::Moon,
                    "Dark Mode",
                    "Deep Nord glass canvas for low-glare aim sessions",
                    draft.mode == ThemeMode::Dark,
                )
                .clicked()
                {
                    switch_mode(draft, ThemeMode::Dark);
                }
                if mode_card(
                    ui,
                    mode_w,
                    Icon::Sun,
                    "Light Mode",
                    "Crisp daylight frosted surfaces with sharp ink contrast",
                    draft.mode == ThemeMode::Light,
                )
                .clicked()
                {
                    switch_mode(draft, ThemeMode::Light);
                }
            });

            ui.add_space(16.0);
            ui.label(
                RichText::new("CURATED PRESETS")
                    .font(fonts::bold(10.5))
                    .color(widgets::text_subtle()),
            );
            ui.add_space(8.0);

            // 2. Responsive Preset Grid (3 cols wide, 2 cols medium, 1 col narrow)
            let cols = if inner_w >= 760.0 {
                3
            } else if inner_w >= 460.0 {
                2
            } else {
                1
            };
            let card_gap = 12.0;
            let card_w = ((inner_w - card_gap * (cols - 1) as f32) / cols as f32).floor();

            for row in PRESETS.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = card_gap;
                    for preset in row {
                        let active = preset_matches(draft, preset);
                        if preset_card(ui, card_w, preset, active).clicked() {
                            let keep_bg_style = draft.background_style;
                            *draft = preset.cfg;
                            draft.background_style = keep_bg_style;
                        }
                    }
                });
                ui.add_space(card_gap);
            }
        },
    );
}

fn switch_mode(draft: &mut AppearanceCfg, target: ThemeMode) {
    if draft.mode == target && !draft.custom_surfaces {
        return;
    }
    draft.mode = target;
    draft.custom_surfaces = false;
    // If the user is still on the opposite default palette, swap accent/highlight
    // cleanly so Light mode gets crisp high-contrast sky/amber and Dark mode gets glacial ice/gold.
    let dark_def = PRESETS[0].cfg;
    let light_def = PRESETS[1].cfg;
    match target {
        ThemeMode::Light => {
            if draft.accent == dark_def.accent {
                draft.accent = light_def.accent;
            }
            if draft.highlight == dark_def.highlight {
                draft.highlight = light_def.highlight;
            }
            if draft.border_color == dark_def.border_color
                || crate::core::ui::theme_palette::luminance(Color32::from_rgb(
                    draft.border_color[0],
                    draft.border_color[1],
                    draft.border_color[2],
                )) < 110.0
            {
                draft.border_color = light_def.border_color;
            }
            draft.canvas_color = light_def.canvas_color;
            draft.surface_color = light_def.surface_color;
        }
        ThemeMode::Dark => {
            if draft.accent == light_def.accent {
                draft.accent = dark_def.accent;
            }
            if draft.highlight == light_def.highlight {
                draft.highlight = dark_def.highlight;
            }
            if draft.border_color == light_def.border_color
                || crate::core::ui::theme_palette::luminance(Color32::from_rgb(
                    draft.border_color[0],
                    draft.border_color[1],
                    draft.border_color[2],
                )) > 160.0
            {
                draft.border_color = dark_def.border_color;
            }
            draft.canvas_color = dark_def.canvas_color;
            draft.surface_color = dark_def.surface_color;
        }
    }
}

fn preset_matches(draft: &AppearanceCfg, preset: &ThemePreset) -> bool {
    draft.mode == preset.cfg.mode
        && draft.accent == preset.cfg.accent
        && draft.highlight == preset.cfg.highlight
        && draft.border_enabled == preset.cfg.border_enabled
        && (!draft.border_enabled || draft.border_color == preset.cfg.border_color)
        && draft.custom_surfaces == preset.cfg.custom_surfaces
        && (!draft.custom_surfaces
            || (draft.canvas_color == preset.cfg.canvas_color
                && draft.surface_color == preset.cfg.surface_color))
}

fn mode_card(
    ui: &mut egui::Ui,
    width: f32,
    icon: Icon,
    title: &str,
    desc: &str,
    active: bool,
) -> egui::Response {
    let pal = theme::palette();
    let height = 62.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = if active {
        theme::lerp_color(pal.surface_2, pal.accent, if pal.dark_mode { 0.16 } else { 0.14 })
    } else {
        theme::lerp_color(pal.surface_2, pal.surface_hover, hover)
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

    let badge = Rect::from_center_size(pos2(rect.left() + 28.0, rect.center().y), Vec2::splat(34.0));
    p.rect_filled(
        badge,
        CornerRadius::same(pal.radius_sm),
        if active {
            pal.accent
        } else {
            pal.surface
        },
    );
    icons::paint(
        &p,
        icon,
        badge.center(),
        16.0,
        if active { pal.on_accent } else { pal.text_weak },
    );

    let text_x = badge.right() + 12.0;
    let text_right = (rect.right() - 34.0).max(text_x + 20.0);
    let tp = ui.painter_at(Rect::from_min_max(
        pos2(text_x, rect.top()),
        pos2(text_right, rect.bottom()),
    ));
    tp.text(
        pos2(text_x, rect.center().y - 8.5),
        Align2::LEFT_CENTER,
        title,
        fonts::bold(13.5),
        pal.text,
    );
    tp.text(
        pos2(text_x, rect.center().y + 9.0),
        Align2::LEFT_CENTER,
        desc,
        fonts::regular(11.0),
        pal.text_subtle,
    );

    if active {
        let check_c = pos2(rect.right() - 18.0, rect.center().y);
        p.circle_filled(check_c, 9.0, pal.accent);
        icons::paint(&p, Icon::Check, check_c, 11.0, pal.on_accent);
    }

    resp
}

fn preset_card(
    ui: &mut egui::Ui,
    width: f32,
    preset: &ThemePreset,
    active: bool,
) -> egui::Response {
    let pal = theme::palette();
    let preview = UiPalette::from_appearance(&preset.cfg, 0);
    let height = 98.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = if active {
        theme::lerp_color(pal.surface_2, pal.surface_hover, 0.35)
    } else {
        theme::lerp_color(pal.surface_2, pal.surface_hover, hover * 0.8)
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

    // Mini visual theme thumbnail strip at top of preset card
    let thumb = Rect::from_min_size(rect.min + vec2(10.0, 10.0), vec2(rect.width() - 20.0, 42.0));
    let tcr = CornerRadius::same(preview.radius_sm);
    p.rect_filled(thumb, tcr, preview.bg);
    p.rect_stroke(thumb, tcr, Stroke::new(1.0, preview.border), StrokeKind::Inside);

    // Mini floating capsule + Bento panel + CTA pill + gold highlight inside thumbnail
    let mini_panel = Rect::from_min_size(thumb.min + vec2(7.0, 7.0), vec2(thumb.width() * 0.56, 28.0));
    p.rect_filled(mini_panel, CornerRadius::same(5), preview.surface);
    p.rect_stroke(
        mini_panel,
        CornerRadius::same(5),
        Stroke::new(1.0, preview.border),
        StrokeKind::Inside,
    );
    p.rect_filled(
        Rect::from_min_size(mini_panel.min + vec2(6.0, 6.0), vec2(mini_panel.width() * 0.45, 4.0)),
        CornerRadius::same(2),
        preview.text,
    );
    p.rect_filled(
        Rect::from_min_size(mini_panel.min + vec2(6.0, 14.0), vec2(mini_panel.width() * 0.65, 3.0)),
        CornerRadius::same(2),
        preview.text_subtle,
    );

    // Mini Accent pill + Highlight dot on right half of thumbnail
    let pill = Rect::from_min_size(
        pos2(mini_panel.right() + 7.0, thumb.top() + 9.0),
        vec2((thumb.right() - mini_panel.right() - 14.0).max(20.0), 11.0),
    );
    p.rect_filled(pill, CornerRadius::same(255), preview.accent);
    let gold_bar = Rect::from_min_size(
        pos2(mini_panel.right() + 7.0, thumb.top() + 24.0),
        vec2((pill.width() * 0.62).max(12.0), 7.0),
    );
    p.rect_filled(gold_bar, CornerRadius::same(255), preview.highlight);

    // Preset title + subtitle
    let text_y = thumb.bottom() + 14.0;
    p.text(
        pos2(rect.left() + 12.0, text_y),
        Align2::LEFT_CENTER,
        preset.name,
        fonts::bold(12.5),
        pal.text,
    );
    p.text(
        pos2(rect.left() + 12.0, text_y + 15.0),
        Align2::LEFT_CENTER,
        preset.subtitle,
        fonts::regular(10.5),
        pal.text_subtle,
    );

    if active {
        let check_c = pos2(rect.right() - 16.0, text_y + 6.0);
        p.circle_filled(check_c, 8.0, pal.accent);
        icons::paint(&p, Icon::Check, check_c, 10.0, pal.on_accent);
    } else {
        // Subtle mode pill ("Dark" / "Light")
        let badge_txt = preset.cfg.mode.as_str();
        p.text(
            pos2(rect.right() - 12.0, text_y),
            Align2::RIGHT_CENTER,
            badge_txt,
            fonts::mono(9.5),
            Color32::from_rgba_unmultiplied(
                pal.text_subtle.r(),
                pal.text_subtle.g(),
                pal.text_subtle.b(),
                180,
            ),
        );
    }

    resp
}
