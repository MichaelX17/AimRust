//! Toggle cards for the Round Setup screen (Map Time Day/Night & Hardcore Mode).

use bevy_egui::egui::{
    self, Align2, CornerRadius, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::config::MapTimeOfDay;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::{fonts, theme, widgets};

pub fn render_map_time_toggle(ui: &mut egui::Ui, time_of_day: &mut MapTimeOfDay) {
    let pal = theme::palette();
    let total_w = ui.available_width();
    let row_h = 66.0;
    let is_night = time_of_day.is_night();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(total_w, row_h), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(response.id, response.hovered());

    let tint = if is_night {
        widgets::accent_cyan()
    } else {
        widgets::target_yellow()
    };
    let fill = if is_night {
        theme::lerp_color(widgets::surface_2(), tint, if pal.dark_mode { 0.14 } else { 0.12 })
    } else {
        theme::lerp_color(widgets::surface_2(), widgets::surface_hover(), hover * 0.7)
    };
    let border = if is_night {
        theme::with_alpha(tint, 175)
    } else {
        theme::lerp_color(widgets::border(), theme::border_hover(), hover)
    };

    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(10), fill);
    if is_night || pal.border_enabled {
        p.rect_stroke(
            rect,
            CornerRadius::same(10),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    }
    p.rect_filled(
        Rect::from_min_size(rect.min + vec2(10.0, 14.0), vec2(3.0, row_h - 28.0)),
        CornerRadius::same(2),
        tint,
    );

    let text_x = rect.left() + 22.0;
    let title_galley = ui
        .painter()
        .layout_no_wrap("Map Time".to_owned(), fonts::bold(14.0), widgets::text());
    let title_w = title_galley.size().x;
    p.galley(
        pos2(text_x, rect.top() + 22.0 - title_galley.size().y * 0.5),
        title_galley,
        widgets::text(),
    );

    let tag_rect = Rect::from_min_size(
        pos2(text_x + title_w + 10.0, rect.top() + 13.0),
        vec2(52.0, 18.0),
    );
    p.rect_filled(
        tag_rect,
        CornerRadius::same(theme::RADIUS_PILL),
        theme::with_alpha(tint, 34),
    );
    p.text(
        tag_rect.center(),
        Align2::CENTER_CENTER,
        if is_night { "NIGHT" } else { "DAY" },
        fonts::mono(9.5),
        tint,
    );

    let desc = if is_night {
        "Low-glare night sky & dark backboard"
    } else {
        "Bright open-horizon daylight arena"
    };
    p.text(
        pos2(text_x, rect.bottom() - 18.0),
        Align2::LEFT_CENTER,
        desc,
        fonts::regular(11.5),
        widgets::text_weak(),
    );

    // Segmented Day / Night pill on the right
    let seg_rect = Rect::from_center_size(
        pos2(rect.right() - 14.0 - 66.0, rect.center().y),
        vec2(132.0, 28.0),
    );
    p.rect_filled(seg_rect, CornerRadius::same(8), pal.recess_bg);
    if pal.border_enabled {
        p.rect_stroke(
            seg_rect,
            CornerRadius::same(8),
            Stroke::new(1.0, pal.border),
            StrokeKind::Inside,
        );
    }

    let half_w = (seg_rect.width() - 4.0) * 0.5;
    let mut seg_clicked = false;
    for (idx, (opt, icon)) in [
        (MapTimeOfDay::Day, Icon::Sun),
        (MapTimeOfDay::Night, Icon::Moon),
    ]
    .into_iter()
    .enumerate()
    {
        let label = opt.as_str();
        let item_rect = Rect::from_min_size(
            pos2(seg_rect.left() + 2.0 + idx as f32 * half_w, seg_rect.top() + 2.0),
            vec2(half_w, seg_rect.height() - 4.0),
        );
        let seg_resp = ui
            .interact(item_rect, ui.id().with(("map_time_seg", idx)), Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        let active = *time_of_day == opt;
        if active {
            p.rect_filled(item_rect, CornerRadius::same(6), pal.accent);
        }
        let fg = if active {
            pal.on_accent
        } else {
            widgets::text_weak()
        };
        icons::paint(
            &p,
            icon,
            pos2(item_rect.left() + 14.0, item_rect.center().y),
            12.0,
            fg,
        );
        p.text(
            pos2(item_rect.left() + 25.0, item_rect.center().y),
            Align2::LEFT_CENTER,
            label,
            if active {
                fonts::bold(11.0)
            } else {
                fonts::medium(11.0)
            },
            fg,
        );
        if seg_resp.clicked() {
            *time_of_day = opt;
            seg_clicked = true;
        }
    }

    if response.clicked() && !seg_clicked {
        *time_of_day = if is_night {
            MapTimeOfDay::Day
        } else {
            MapTimeOfDay::Night
        };
    }
}

pub fn render_hardcore_toggle(ui: &mut egui::Ui, enabled: &mut bool) {
    let pal = theme::palette();
    let total_w = ui.available_width();
    let row_h = 66.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(total_w, row_h), Sense::click());
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if response.clicked() {
        *enabled = !*enabled;
    }
    let hover = ui.ctx().animate_bool_responsive(response.id, response.hovered());

    let fill = if *enabled {
        theme::lerp_color(
            widgets::surface_2(),
            widgets::negative(),
            if pal.dark_mode { 0.20 } else { 0.14 },
        )
    } else {
        theme::lerp_color(widgets::surface_2(), widgets::surface_hover(), hover * 0.7)
    };
    let border = if *enabled {
        theme::with_alpha(widgets::negative(), 180)
    } else {
        theme::lerp_color(widgets::border(), theme::border_hover(), hover)
    };

    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(10), fill);
    if *enabled || pal.border_enabled {
        p.rect_stroke(
            rect,
            CornerRadius::same(10),
            Stroke::new(1.0, border),
            StrokeKind::Inside,
        );
    }

    let bar_color = if *enabled {
        widgets::negative()
    } else {
        widgets::text_subtle()
    };
    p.rect_filled(
        Rect::from_min_size(rect.min + vec2(10.0, 14.0), vec2(3.0, row_h - 28.0)),
        CornerRadius::same(2),
        bar_color,
    );

    let text_x = rect.left() + 22.0;
    let title_galley = ui
        .painter()
        .layout_no_wrap("Hardcore Mode".to_owned(), fonts::bold(14.0), widgets::text());
    let title_w = title_galley.size().x;
    p.galley(
        pos2(text_x, rect.top() + 22.0 - title_galley.size().y * 0.5),
        title_galley,
        widgets::text(),
    );

    let tag_text = if *enabled { "DEAD OR ALIVE" } else { "OFF" };
    let tag_color = if *enabled {
        widgets::negative()
    } else {
        widgets::text_subtle()
    };
    let tag_rect = Rect::from_min_size(
        pos2(text_x + title_w + 10.0, rect.top() + 13.0),
        vec2(if *enabled { 92.0 } else { 36.0 }, 18.0),
    );
    p.rect_filled(
        tag_rect,
        CornerRadius::same(theme::RADIUS_PILL),
        theme::with_alpha(tag_color, 34),
    );
    p.text(
        tag_rect.center(),
        Align2::CENTER_CENTER,
        tag_text,
        fonts::mono(9.5),
        tag_color,
    );

    p.text(
        pos2(text_x, rect.bottom() - 18.0),
        Align2::LEFT_CENTER,
        "One missed shot immediately ends the round",
        fonts::regular(11.5),
        widgets::text_weak(),
    );

    let switch_rect = Rect::from_center_size(
        pos2(rect.right() - 16.0 - 23.0, rect.center().y),
        vec2(46.0, 24.0),
    );
    theme::animated_toggle(
        ui,
        response.id.with("switch"),
        *enabled,
        widgets::negative(),
        switch_rect,
    );
}
