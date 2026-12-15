//! Heronite-inspired Nord Glass + AppImage-Hub Native egui Studio design system.
//!
//! Visual DNA:
//! - Deep Nord night canvas (`#07090C`) with atmospheric glacial-ice top lighting
//! - Generous `18px–20px` rounded glass panels (`#141922`) with 1px top specular
//!   rims and Wayland-safe opaque hairline borders
//! - Signature Heronite floating pill top navigation bar (freeing horizontal space)
//! - Crisp white primary Play pills (`#F3F5F7` -> `#FFFFFF`), glacial ice (`#A5DCEB`)
//!   selection/telemetry accent, and warm gold (`#F5CD5B`) reserved for records & targets
//! - AppImage-Hub's real system font weights, Lucide vector icons, `Ctrl+K` palette,
//!   and smooth `animate_bool_responsive` hover physics.

use bevy::prelude::*;
use bevy_egui::egui::{
    self, Align, Align2, Color32, CornerRadius, Layout, Margin, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Vec2, pos2, vec2,
};

use crate::core::config::BackgroundStyle;
use crate::core::state::AppState;
use crate::core::ui::icons::{self, Icon};
use crate::core::ui::menu::sidebar::{self, APP_LOGO_KEY, NavTab};
use crate::core::ui::{animated_bg, fonts, theme_palette};

pub const RADIUS_PILL: u8 = 255;

#[inline]
pub fn palette() -> theme_palette::UiPalette {
    theme_palette::current()
}
#[inline]
#[allow(dead_code)]
pub fn radius_panel() -> u8 {
    theme_palette::current().radius_panel
}
#[inline]
pub fn radius_lg() -> u8 {
    theme_palette::current().radius_lg
}
#[inline]
pub fn radius_md() -> u8 {
    theme_palette::current().radius_md
}
#[inline]
#[allow(dead_code)]
pub fn radius_sm() -> u8 {
    theme_palette::current().radius_sm
}
#[inline]
pub fn play_fill() -> Color32 {
    theme_palette::current().play_fill
}
#[inline]
#[allow(dead_code)]
pub fn play_fill_hover() -> Color32 {
    theme_palette::current().play_fill_hover
}
#[inline]
pub fn play_text() -> Color32 {
    theme_palette::current().play_text
}
#[inline]
pub fn on_accent() -> Color32 {
    theme_palette::current().on_accent
}
#[inline]
pub fn divider_color() -> Color32 {
    theme_palette::current().divider
}
#[inline]
#[allow(dead_code)]
pub fn specular() -> Color32 {
    theme_palette::current().specular
}
#[inline]
pub fn border_hover() -> Color32 {
    theme_palette::current().border_hover
}
#[inline]
pub fn capsule_bg() -> Color32 {
    theme_palette::current().capsule_bg
}
#[inline]
pub fn recess_bg() -> Color32 {
    theme_palette::current().recess_bg
}
#[inline]
pub fn chart_line() -> Color32 {
    theme_palette::current().chart_line
}
#[inline]
pub fn backdrop() -> Color32 {
    theme_palette::current().backdrop
}

#[inline]
pub fn with_alpha(c: Color32, alpha: u8) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

#[inline]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| ((x as f32) + ((y as f32) - (x as f32)) * t).round() as u8;
    // `Color32` stores premultiplied RGBA channels; interpolate directly in premultiplied
    // space so translucent inputs (e.g. `TRANSPARENT`) never double-premultiply toward grey.
    Color32::from_rgba_premultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

/// Paints the full-bleed canvas backdrop according to `AppearanceCfg::background_style`:
/// either the classic static base + top ambient glow or the animated blurry cloud field.
pub fn paint_canvas_background(ctx: &egui::Context, painter: &egui::Painter, rect: Rect) {
    let pal = palette();
    match pal.background_style {
        BackgroundStyle::Static => {
            painter.rect_filled(rect, CornerRadius::ZERO, pal.bg);
            paint_canvas_ambient(painter, rect, pal.accent);
        }
        BackgroundStyle::Animated => {
            animated_bg::paint_animated_background(
                ctx,
                painter,
                rect,
                pal.bg,
                pal.animated_bg_color,
                pal.dark_mode,
            );
        }
    }
}

/// Hardware-interpolated ambient glow across the top of the canvas.
pub fn paint_canvas_ambient(painter: &egui::Painter, rect: Rect, accent: Color32) {
    let pal = palette();
    let strength = pal.ambient_glow;
    if strength <= 0.01 {
        return;
    }
    let band_h = 260.0_f32.min(rect.height());
    if band_h <= 1.0 || rect.width() <= 1.0 {
        return;
    }
    let left_a = ((if pal.dark_mode { 24.0 } else { 30.0 }) * strength).round() as u8;
    let right_a = ((if pal.dark_mode { 13.0 } else { 18.0 }) * strength).round() as u8;
    let top_left = with_alpha(accent, left_a);
    let top_right = with_alpha(pal.highlight, right_a);
    let bottom = Color32::TRANSPARENT;

    let mut mesh = egui::Mesh::default();
    let y0 = rect.top();
    let y1 = rect.top() + band_h;
    mesh.colored_vertex(pos2(rect.left(), y0), top_left);
    mesh.colored_vertex(pos2(rect.right(), y0), top_right);
    mesh.colored_vertex(pos2(rect.right(), y1), bottom);
    mesh.colored_vertex(pos2(rect.left(), y1), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(egui::Shape::mesh(mesh));
}

/// Paints a bilinearly-interpolated 4-corner gradient strictly clipped to a
/// rounded rectangle (zero square corner bleed).
pub fn paint_rounded_gradient(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    tl: Color32,
    tr: Color32,
    br: Color32,
    bl: Color32,
) {
    let w = rect.width();
    let h = rect.height();
    if w <= 1.0 || h <= 1.0 {
        return;
    }
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    let color_at = |p: Pos2| -> Color32 {
        let u = ((p.x - rect.left()) / w).clamp(0.0, 1.0);
        let v = ((p.y - rect.top()) / h).clamp(0.0, 1.0);
        let top = lerp_color(tl, tr, u);
        let bot = lerp_color(bl, br, u);
        lerp_color(top, bot, v)
    };

    let mut ring = Vec::with_capacity(36);
    let steps = 8usize;
    let corners = [
        (pos2(rect.right() - r, rect.top() + r), -std::f32::consts::FRAC_PI_2, 0.0),
        (pos2(rect.right() - r, rect.bottom() - r), 0.0, std::f32::consts::FRAC_PI_2),
        (pos2(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (pos2(rect.left() + r, rect.top() + r), std::f32::consts::PI, std::f32::consts::PI * 1.5),
    ];
    for (center, a0, a1) in corners {
        for s in 0..=steps {
            let a = a0 + (a1 - a0) * (s as f32 / steps as f32);
            ring.push(pos2(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }

    let mut mesh = egui::Mesh::default();
    let center = rect.center();
    mesh.colored_vertex(center, color_at(center));
    for &p in &ring {
        mesh.colored_vertex(p, color_at(p));
    }
    let n = ring.len() as u32;
    for i in 0..n {
        let next = (i + 1) % n;
        mesh.add_triangle(0, 1 + i, 1 + next);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Paints a Heronite-style rounded glass panel with optional AppImage-Hub
/// 1px top specular rim and smooth animated hover border.
pub fn paint_bento_card(
    painter: &egui::Painter,
    rect: Rect,
    hover_t: f32,
    accent_rim: Option<Color32>,
) {
    let pal = palette();
    let r = CornerRadius::same(pal.radius_panel);
    let fill = lerp_color(pal.surface, pal.surface_2, hover_t * 0.42);
    painter.rect_filled(rect, r, fill);

    // Subtle top specular highlight (AppImage-Hub signature)
    if pal.specular_rim && rect.width() > 44.0 {
        let inset = pal.radius_panel as f32;
        let rim = match accent_rim {
            Some(c) => lerp_color(pal.specular, c, 0.30 + hover_t * 0.20),
            None => lerp_color(pal.specular, Color32::WHITE, hover_t * 0.06),
        };
        painter.line_segment(
            [
                pos2(rect.left() + inset, rect.top() + 0.75),
                pos2(rect.right() - inset, rect.top() + 0.75),
            ],
            Stroke::new(1.0, rim),
        );
    }

    if pal.border_enabled {
        let stroke_col = match accent_rim {
            Some(c) => lerp_color(lerp_color(pal.border, c, 0.40), c, hover_t * 0.45),
            None => lerp_color(pal.border, pal.border_hover, hover_t),
        };
        painter.rect_stroke(rect, r, Stroke::new(1.0, stroke_col), StrokeKind::Inside);
    }
}

/// Heronite-style eyebrow with leading 24px hairline rule (`──── LABEL`).
pub fn eyebrow(ui: &mut egui::Ui, label: &str, color: Color32) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let (rule_rect, _) = ui.allocate_exact_size(vec2(24.0, 12.0), Sense::hover());
        ui.painter().line_segment(
            [
                pos2(rule_rect.left(), rule_rect.center().y),
                pos2(rule_rect.right(), rule_rect.center().y),
            ],
            Stroke::new(1.5, with_alpha(color, 170)),
        );
        ui.label(
            RichText::new(label.to_uppercase())
                .font(fonts::bold(10.5))
                .color(color),
        );
    });
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonTone {
    /// Crisp Heronite pure-light Play pill (`#F3F5F7` -> `#FFFFFF`, dark ink).
    Primary,
    /// Glacial ice accent pill (`#A5DCEB` -> `#CBEEF8`, dark ink).
    Accent,
    /// Calm Nord glass pill (`#1B212C` -> `#232A38`, hairline border).
    Secondary,
    Ghost,
    Danger,
}

/// Modern Heronite pill action button with optional Lucide vector icon,
/// real Bold/Medium typography, and smooth animated hover transitions.
pub fn pill_action(
    ui: &mut egui::Ui,
    icon: Option<Icon>,
    label: &str,
    tone: ButtonTone,
    height: f32,
) -> egui::Response {
    let font = if matches!(tone, ButtonTone::Primary | ButtonTone::Accent | ButtonTone::Danger) {
        fonts::bold(13.0)
    } else {
        fonts::medium(13.0)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
    let icon_w = if icon.is_some() { 14.0 + 7.0 } else { 0.0 };
    let pad_x = if label.is_empty() {
        10.0
    } else if ui.available_width() < 420.0 {
        13.0
    } else {
        16.0
    };
    let desired = vec2((galley.size().x + icon_w + pad_x * 2.0).ceil(), height);

    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let pal = palette();
    let (base_fill, hover_fill, fg, border_col) = match tone {
        ButtonTone::Primary => (
            pal.play_fill,
            pal.play_fill_hover,
            pal.play_text,
            Color32::TRANSPARENT,
        ),
        ButtonTone::Accent => (
            pal.accent,
            pal.accent_glow,
            pal.on_accent,
            Color32::TRANSPARENT,
        ),
        ButtonTone::Secondary => (pal.surface_2, pal.surface_hover, pal.text, pal.border),
        ButtonTone::Ghost => (
            Color32::TRANSPARENT,
            pal.surface_hover,
            pal.text_weak,
            Color32::TRANSPARENT,
        ),
        ButtonTone::Danger => (
            pal.negative,
            lerp_color(pal.negative, Color32::WHITE, 0.14),
            Color32::from_rgb(252, 252, 254),
            Color32::TRANSPARENT,
        ),
    };

    let fill = lerp_color(base_fill, hover_fill, hover);
    let fg = if matches!(tone, ButtonTone::Ghost) {
        lerp_color(fg, pal.text, hover)
    } else {
        fg
    };

    let cr = CornerRadius::same(RADIUS_PILL);
    if fill.a() > 0 {
        ui.painter().rect_filled(rect, cr, fill);
    }
    if pal.border_enabled && border_col.a() > 0 {
        let stroke = lerp_color(border_col, pal.border_hover, hover);
        ui.painter()
            .rect_stroke(rect, cr, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }

    let content_w = galley.size().x + icon_w;
    let mut x = rect.center().x - content_w * 0.5;
    if let Some(ic) = icon {
        icons::paint(ui.painter(), ic, pos2(x + 7.0, rect.center().y), 14.0, fg);
        x += icon_w;
    }
    if !label.is_empty() {
        ui.painter()
            .galley(pos2(x, rect.center().y - galley.size().y * 0.5), galley, fg);
    }
    resp
}

/// Crisp circular glass icon button with smooth hover fill and optional status dot.
pub fn icon_button(
    ui: &mut egui::Ui,
    icon: Icon,
    size: f32,
    badge_dot: Option<Color32>,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(tooltip);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let pal = palette();
    let fill = lerp_color(pal.capsule_bg, pal.surface_hover, hover);
    let stroke = lerp_color(pal.border, pal.border_hover, hover);
    let fg = lerp_color(pal.text_weak, pal.text, hover);
    let cr = CornerRadius::same(RADIUS_PILL);

    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);
    if pal.border_enabled && stroke.a() > 0 {
        p.rect_stroke(rect, cr, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }
    icons::paint(&p, icon, rect.center(), size * 0.46, fg);

    if let Some(dot) = badge_dot {
        p.circle_filled(rect.center() + vec2(6.0, -6.0), 3.0, dot);
    }
    resp
}

pub fn keycap(ui: &mut egui::Ui, text: &str) {
    let pal = palette();
    let galley = ui
        .painter()
        .layout_no_wrap(text.to_owned(), fonts::mono(10.0), pal.text_weak);
    let desired = vec2(galley.size().x + 12.0, 20.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    paint_keycap(
        ui.painter_at(rect),
        rect,
        text,
        pal.surface_2,
        pal.text_weak,
        true,
    );
}

pub fn paint_keycap(
    painter: egui::Painter,
    rect: Rect,
    text: &str,
    bg: Color32,
    fg: Color32,
    bordered: bool,
) {
    let cr = CornerRadius::same(5);
    painter.rect_filled(rect, cr, bg);
    if bordered && palette().border_enabled {
        painter.rect_stroke(
            rect,
            cr,
            Stroke::new(1.0, palette().border),
            StrokeKind::Inside,
        );
    }
    painter.text(rect.center(), Align2::CENTER_CENTER, text, fonts::mono(10.0), fg);
}

/// Animated pill toggle switch (`44 x 24`) with sliding thumb.
pub fn animated_toggle(
    ui: &mut egui::Ui,
    id: egui::Id,
    on: bool,
    active_color: Color32,
    rect: Rect,
) {
    let pal = palette();
    let t = ui.ctx().animate_bool_responsive(id, on);
    let track_fill = lerp_color(pal.surface_hover, active_color, t);
    let border_col = lerp_color(pal.border, active_color, t);
    let radius = rect.height() * 0.5;

    let p = ui.painter_at(rect);
    p.rect_filled(rect, CornerRadius::same(radius.round() as u8), track_fill);
    p.rect_stroke(
        rect,
        CornerRadius::same(radius.round() as u8),
        Stroke::new(1.0, border_col),
        StrokeKind::Inside,
    );
    let knob_x = egui::lerp((rect.left() + radius)..=(rect.right() - radius), t);
    let knob_center = pos2(knob_x, rect.center().y);
    p.circle_filled(knob_center + vec2(0.0, 1.0), 8.5, Color32::from_black_alpha(45));
    p.circle_filled(knob_center, 8.5, Color32::WHITE);
}

pub fn divider(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::ZERO, palette().divider);
}

/// Shared `egui::Area` ID for full-screen shell pages so switching tabs/states never triggers
/// an `Area` sizing pass (blank frame) or default `fade_in` opacity dip across the whole screen.
pub const SHELL_AREA_ID: &str = "aimrust_launcher_shell";
/// Shared transition slot key for full-screen shell content entrances.
pub const SHELL_ENTRANCE_SLOT: &str = "aimrust_shell_entrance";

const ENTRANCE_DURATION_SECS: f32 = 0.28;
const ENTRANCE_SLIDE_PX: f32 = 20.0;

/// Per-frame opacity and horizontal offset for a smooth content entrance animation.
#[derive(Clone, Copy, Debug)]
pub struct ContentEntrance {
    pub opacity: f32,
    pub slide_x: f32,
}

#[derive(Clone, Copy)]
struct EntranceState {
    key: egui::Id,
    order: i32,
    direction: f32,
    started_at: f64,
    last_pass: u64,
}

/// Computes a smooth sine ease-out fade + directional horizontal glide whenever `content_key`
/// changes within `slot_id` (and optionally when re-entering after a multi-frame gap, e.g. from gameplay).
pub fn content_entrance(
    ctx: &egui::Context,
    slot_id: &'static str,
    content_key: egui::Id,
    order: i32,
    trigger_on_reenter: bool,
) -> ContentEntrance {
    let slot = egui::Id::new(slot_id);
    let now = ctx.input(|i| i.time);
    let dt = ctx.input(|i| i.predicted_dt).clamp(0.0, 0.016);
    let pass = ctx.cumulative_pass_nr();

    let prev = ctx.data(|d| d.get_temp::<EntranceState>(slot));
    let (started_at, direction) = match prev {
        None => {
            ctx.data_mut(|d| {
                d.insert_temp(
                    slot,
                    EntranceState {
                        key: content_key,
                        order,
                        direction: 1.0,
                        started_at: now - f64::from(ENTRANCE_DURATION_SECS) - 1.0,
                        last_pass: pass,
                    },
                );
            });
            return ContentEntrance {
                opacity: 1.0,
                slide_x: 0.0,
            };
        }
        Some(s)
            if s.key != content_key
                || (trigger_on_reenter && pass > s.last_pass.saturating_add(2)) =>
        {
            let dir = if order < s.order { -1.0 } else { 1.0 };
            ctx.data_mut(|d| {
                d.insert_temp(
                    slot,
                    EntranceState {
                        key: content_key,
                        order,
                        direction: dir,
                        started_at: now,
                        last_pass: pass,
                    },
                );
            });
            (now, dir)
        }
        Some(s) => {
            if s.last_pass != pass {
                ctx.data_mut(|d| {
                    d.insert_temp(
                        slot,
                        EntranceState {
                            key: s.key,
                            order: s.order,
                            direction: s.direction,
                            started_at: s.started_at,
                            last_pass: pass,
                        },
                    );
                });
            }
            (s.started_at, s.direction)
        }
    };

    let elapsed = (now - started_at).max(0.0) as f32 + dt * 0.5;
    let raw_t = (elapsed / ENTRANCE_DURATION_SECS).clamp(0.0, 1.0);
    if raw_t < 1.0 {
        ctx.request_repaint();
    }
    // Gentle sine ease-out: soft start (no sharp pop) and silky zero-velocity landing.
    let eased = (raw_t * std::f32::consts::FRAC_PI_2).sin();
    ContentEntrance {
        opacity: eased,
        slide_x: direction * (1.0 - eased) * ENTRANCE_SLIDE_PX,
    }
}

/// Heronite-inspired top-capsule launcher shell:
/// - Full-bleed deep Nord black canvas (`#07090C`) with top glacial ambient glow
/// - Sleek top glass navigation bar: Brand lockup (left), floating glass capsule
///   navigation tabs (center), Quick Launch `Ctrl+K` pill + Quit icon (right)
/// - Generous centered content column (`max 1380px`) with zero wasted sidebar space.
pub fn launcher_shell(
    ctx: &egui::Context,
    id: &'static str,
    size: Vec2,
    active_tab: NavTab,
    next_state: &mut NextState<AppState>,
    exit: &mut MessageWriter<AppExit>,
    render_content: impl FnOnce(&mut egui::Ui, f32, &mut NextState<AppState>),
) {
    egui::Area::new(egui::Id::new(SHELL_AREA_ID))
        .fixed_pos(Pos2::ZERO)
        .fade_in(false)
        .show(ctx, |ui| {
            let (full_rect, _) = ui.allocate_exact_size(size, Sense::hover());
            paint_canvas_background(ctx, ui.painter(), full_rect);

            let pad_x = if size.x < 780.0 { 16.0 } else { 32.0 };
            let col_w = (full_rect.width() - pad_x * 2.0).clamp(280.0, 1380.0);
            let col_x = full_rect.center().x - col_w * 0.5;

            // 1. Top Navigation Bar (52px)
            let top_h = 52.0;
            let top_rect = Rect::from_min_size(pos2(col_x, full_rect.top() + 14.0), vec2(col_w, top_h));
            let mut top_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(top_rect)
                    .layout(Layout::left_to_right(Align::Center)),
            );
            top_ui.set_clip_rect(full_rect);
            render_top_nav_bar(&mut top_ui, col_w, active_tab, next_state);

            // 2. Main Content Stage (smooth fade + directional horizontal glide on tab/screen change)
            let body_top = top_rect.bottom() + 14.0;
            let body_h = (full_rect.bottom() - body_top - 16.0).max(120.0);
            let entrance = content_entrance(
                ctx,
                SHELL_ENTRANCE_SLOT,
                egui::Id::new(("launcher_tab", active_tab)),
                active_tab.order(),
                true,
            );
            let body_clip =
                Rect::from_min_max(pos2(full_rect.left(), top_rect.bottom() + 2.0), full_rect.max);
            let body_rect =
                Rect::from_min_size(pos2(col_x + entrance.slide_x, body_top), vec2(col_w, body_h));
            let mut body_ui = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(id)
                    .max_rect(body_rect)
                    .layout(Layout::top_down(Align::Min)),
            );
            body_ui.set_clip_rect(body_clip);
            if entrance.opacity < 0.999 {
                body_ui.multiply_opacity(entrance.opacity);
            }
            render_content(&mut body_ui, col_w, next_state);
        });

    crate::core::ui::exit_modal::render_exit_confirm_modal(ctx, size, exit);
    crate::core::ui::update_modal::render_update_modal(ctx, size);
}

fn render_top_nav_bar(
    ui: &mut egui::Ui,
    width: f32,
    active_tab: NavTab,
    next_state: &mut NextState<AppState>,
) {
    let row_rect = ui.max_rect();

    let pal = palette();

    // Left: Brand Lockup (AimRust Logo + Bold Wordmark)
    let brand_w = if width < 680.0 { 42.0 } else { 150.0 };
    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_size(row_rect.min, vec2(brand_w, row_rect.height())))
            .layout(Layout::left_to_right(Align::Center)),
    );
    render_brand_lockup(&mut left_ui, width >= 680.0);

    // Center: Floating Heronite Glass Capsule Navigation (single-pass galley measurement)
    let nav_items = [
        ("Overview", Icon::Dashboard, NavTab::Dashboard),
        ("Scenarios", Icon::Crosshair, NavTab::PlayTasks),
        ("Sens Finder", Icon::Sparkles, NavTab::SensFinder),
        ("Leaderboard", Icon::Trophy, NavTab::Leaderboard),
        ("Appearance", Icon::Palette, NavTab::Appearance),
        ("Settings", Icon::Sliders, NavTab::Settings),
    ];
    let compact_nav = width < 1040.0;
    let pad_x = if compact_nav { 9.0 } else { 13.0 };
    let icon_space = if compact_nav { 0.0 } else { 18.0 };
    let mut tabs_total_w = 0.0;
    let measured = std::array::from_fn::<_, 6, _>(|i| {
        let (label, icon, tab) = nav_items[i];
        let active = active_tab == tab;
        let font = if active {
            fonts::bold(12.5)
        } else {
            fonts::medium(12.5)
        };
        let galley = ui
            .painter()
            .layout_no_wrap(label.to_owned(), font, Color32::PLACEHOLDER);
        let tab_w = (galley.size().x + icon_space + pad_x * 2.0).ceil();
        tabs_total_w += tab_w;
        if i > 0 {
            tabs_total_w += 2.0;
        }
        (icon, tab, active, galley, tab_w)
    });
    let capsule_w = (tabs_total_w + 8.0).min((width - brand_w - 92.0).max(240.0));
    let center_rect = Rect::from_center_size(row_rect.center(), vec2(capsule_w, 40.0));
    let mut center_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(center_rect)
            .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
    );
    egui::Frame::new()
        .fill(pal.capsule_bg)
        .stroke(if pal.border_enabled {
            Stroke::new(1.0, pal.border)
        } else {
            Stroke::NONE
        })
        .corner_radius(CornerRadius::same(RADIUS_PILL))
        .inner_margin(Margin::same(3))
        .show(&mut center_ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (icon, tab, active, galley, tab_w) in measured {
                    if nav_capsule_tab(ui, icon, galley, tab_w, active, compact_nav).clicked() {
                        ui.ctx().request_repaint();
                        match tab {
                            NavTab::Dashboard | NavTab::Leaderboard => {
                                sidebar::set_dashboard_tab(ui.ctx(), tab);
                                if active_tab != tab {
                                    next_state.set(AppState::Menu);
                                }
                            }
                            NavTab::PlayTasks => next_state.set(AppState::TaskSelect),
                            NavTab::SensFinder => {
                                if active_tab != NavTab::SensFinder {
                                    next_state.set(AppState::SensFinderSetup);
                                }
                            }
                            NavTab::Appearance => {
                                if active_tab != NavTab::Appearance {
                                    next_state.set(AppState::Appearance);
                                }
                            }
                            NavTab::Settings => {
                                if active_tab != NavTab::Settings {
                                    next_state.set(AppState::Settings);
                                }
                            }
                        }
                    }
                }
            });
        });

    // Right: Quick Launch (Ctrl+K) pill + Updates button + Exit button
    let show_full_chip = width >= 1140.0;
    let allow_update_pill = width >= 940.0;
    let update_w = if allow_update_pill && crate::core::ui::update_modal::wants_status_pill(ui.ctx()) {
        118.0
    } else {
        42.0
    };
    let right_w = if show_full_chip {
        246.0 + update_w
    } else {
        82.0 + update_w
    };
    let right_rect = Rect::from_min_size(
        pos2(row_rect.right() - right_w, row_rect.top()),
        vec2(right_w, row_rect.height()),
    );
    let mut right_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(Layout::right_to_left(Align::Center)),
    );
    right_ui.spacing_mut().item_spacing.x = 8.0;

    crate::core::ui::exit_modal::exit_icon_button(&mut right_ui, 34.0);
    crate::core::ui::update_modal::update_nav_button(&mut right_ui, 34.0, allow_update_pill);

    if show_full_chip {
        render_quick_launch_chip(&mut right_ui, 196.0);
    } else if icon_button(&mut right_ui, Icon::Search, 34.0, None, "Quick Launch (Ctrl+K)").clicked() {
        right_ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new("open_command_palette_req"), true);
        });
    }
}

fn render_brand_lockup(ui: &mut egui::Ui, show_text: bool) {
    let pal = palette();
    let logo_tex = ui
        .ctx()
        .data(|d| d.get_temp::<egui::TextureId>(egui::Id::new(APP_LOGO_KEY)));
    if let Some(tex_id) = logo_tex {
        ui.add(
            egui::Image::new(egui::load::SizedTexture::new(tex_id, Vec2::splat(30.0)))
                .corner_radius(CornerRadius::same(8)),
        );
    } else {
        let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
        ui.painter()
            .rect_filled(r, CornerRadius::same(8), pal.surface_2);
    }
    if !show_text {
        return;
    }
    ui.add_space(6.0);
    let title_galley = ui
        .painter()
        .layout_no_wrap("AimRust".to_owned(), fonts::bold(15.5), pal.text);
    let ver_galley = ui.painter().layout_no_wrap(
        concat!("v", env!("CARGO_PKG_VERSION")).to_owned(),
        fonts::mono(9.5),
        pal.text_subtle,
    );
    let text_w = title_galley.size().x.max(ver_galley.size().x).ceil();
    let (text_rect, _) = ui.allocate_exact_size(vec2(text_w, 30.0), Sense::hover());
    let total_text_h = title_galley.size().y + ver_galley.size().y;
    let start_y = text_rect.center().y - total_text_h * 0.5;
    let p = ui.painter_at(text_rect);
    p.galley(pos2(text_rect.left(), start_y), title_galley, pal.text);
    p.galley(
        pos2(text_rect.left(), start_y + 17.5),
        ver_galley,
        pal.text_subtle,
    );
}

fn nav_capsule_tab(
    ui: &mut egui::Ui,
    icon: Icon,
    galley: std::sync::Arc<egui::Galley>,
    tab_w: f32,
    active: bool,
    compact: bool,
) -> egui::Response {
    let pal = palette();
    let icon_space = if compact { 0.0 } else { 18.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(tab_w, 32.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());
    let active_t = ui.ctx().animate_bool_with_time_and_easing(
        resp.id.with("active"),
        active,
        ENTRANCE_DURATION_SECS,
        egui::emath::easing::quadratic_out,
    );

    let inactive_fill = lerp_color(Color32::TRANSPARENT, pal.surface_hover, hover);
    let fill = lerp_color(inactive_fill, pal.accent, active_t);
    let inactive_fg = lerp_color(pal.text_weak, pal.text, hover);
    let fg = lerp_color(inactive_fg, pal.on_accent, active_t);

    let p = ui.painter_at(rect);
    if fill.a() > 0 {
        p.rect_filled(rect, CornerRadius::same(RADIUS_PILL), fill);
    }
    let content_w = galley.size().x + icon_space;
    let mut x = rect.center().x - content_w * 0.5;
    if !compact {
        icons::paint(&p, icon, pos2(x + 7.0, rect.center().y), 13.5, fg);
        x += icon_space;
    }
    p.galley(pos2(x, rect.center().y - galley.size().y * 0.5), galley, fg);
    resp
}

fn render_quick_launch_chip(ui: &mut egui::Ui, width: f32) {
    let pal = palette();
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 34.0), Sense::click());
    let resp = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Quick Launch any scenario (Ctrl+K)");
    let hover = ui.ctx().animate_bool_responsive(resp.id, resp.hovered());

    let fill = lerp_color(pal.capsule_bg, pal.surface_hover, hover * 0.8);
    let stroke = lerp_color(pal.border, pal.border_hover, hover);
    let cr = CornerRadius::same(RADIUS_PILL);

    let p = ui.painter_at(rect);
    p.rect_filled(rect, cr, fill);
    if pal.border_enabled && stroke.a() > 0 {
        p.rect_stroke(rect, cr, Stroke::new(1.0, stroke), StrokeKind::Inside);
    }

    icons::paint(
        &p,
        Icon::Search,
        pos2(rect.left() + 15.0, rect.center().y),
        13.5,
        lerp_color(pal.text_subtle, pal.text_weak, hover),
    );
    p.text(
        pos2(rect.left() + 29.0, rect.center().y),
        Align2::LEFT_CENTER,
        "Quick Launch",
        fonts::regular(12.0),
        pal.text_subtle,
    );
    let key_rect = Rect::from_center_size(pos2(rect.right() - 28.0, rect.center().y), vec2(40.0, 19.0));
    paint_keycap(
        ui.painter_at(key_rect),
        key_rect,
        "Ctrl+K",
        pal.surface_2,
        pal.text_subtle,
        true,
    );

    if resp.clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(egui::Id::new("open_command_palette_req"), true);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lerp_and_with_alpha_preserve_premultiplied_invariants() {
        // Midpoint between transparent and pure white must stay premultiplied white (128,128,128,128),
        // not double-premultiplied dark grey (64,64,64,128).
        let mid = lerp_color(Color32::TRANSPARENT, Color32::WHITE, 0.5);
        assert_eq!(mid.a(), 128);
        assert_eq!(mid.r(), 128);
        assert_eq!(mid.g(), 128);
        assert_eq!(mid.b(), 128);

        // Changing alpha on an already semi-transparent color preserves its unmultiplied RGB hue.
        let translucent = with_alpha(Color32::from_rgb(160, 120, 240), 64);
        let restored = with_alpha(translucent, 255);
        assert!((restored.r() as i16 - 160).abs() <= 4);
        assert!((restored.g() as i16 - 120).abs() <= 4);
        assert!((restored.b() as i16 - 240).abs() <= 4);
    }
}
