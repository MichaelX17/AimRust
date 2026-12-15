//! Minimalist procedural vector icons modeled after Lucide (1.65px strokes on a 24x24 grid).
//!
//! Zero external icon-font dependencies and razor-sharp rendering at any DPI scale.

use bevy_egui::egui::{
    self, Color32, CornerRadius, Pos2, Rect, Shape, Stroke, StrokeKind, pos2, vec2,
};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Dashboard,
    Play,
    Crosshair,
    Trophy,
    Sliders,
    Search,
    Bell,
    Refresh,
    LogOut,
    Clock,
    Flame,
    Check,
    Close,
    TrendUp,
    BarChart,
    List,
    Pause,
    ArrowRight,
    ChevronLeft,
    ChevronRight,
    Command,
    Palette,
    Sun,
    Moon,
    Sparkles,
    Download,
}

/// Paints `icon` centered at `center` with edge length `size` and `color`.
pub fn paint(painter: &egui::Painter, icon: Icon, center: Pos2, size: f32, color: Color32) {
    let s = size / 24.0;
    let sw = (1.65 * s).clamp(1.2, 2.3);
    let stroke = Stroke::new(sw, color);

    let pt = |x: f32, y: f32| -> Pos2 { pos2(center.x + (x - 12.0) * s, center.y + (y - 12.0) * s) };
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([pt(a.0, a.1), pt(b.0, b.1)], stroke);
    };
    let poly = |pts: &[(f32, f32)]| {
        for seg in pts.windows(2) {
            painter.line_segment([pt(seg[0].0, seg[0].1), pt(seg[1].0, seg[1].1)], stroke);
        }
    };
    let arc = |cx: f32, cy: f32, r: f32, a0: f32, sweep: f32, steps: usize| {
        let mut prev = pt(cx + r * a0.cos(), cy + r * a0.sin());
        for i in 1..=steps {
            let a = a0 + (i as f32 / steps as f32) * sweep;
            let curr = pt(cx + r * a.cos(), cy + r * a.sin());
            painter.line_segment([prev, curr], stroke);
            prev = curr;
        }
    };

    match icon {
        Icon::Dashboard => {
            let cr = CornerRadius::same((2.0 * s).round().max(1.0) as u8);
            for (x, y) in [(3.5, 3.5), (14.0, 3.5), (3.5, 14.0), (14.0, 14.0)] {
                let r = Rect::from_min_max(pt(x, y), pt(x + 6.5, y + 6.5));
                painter.rect_stroke(r, cr, stroke, StrokeKind::Middle);
            }
        }
        Icon::Play => {
            painter.add(Shape::convex_polygon(
                vec![pt(7.5, 5.2), pt(19.2, 12.0), pt(7.5, 18.8)],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Crosshair => {
            painter.circle_stroke(pt(12.0, 12.0), 7.5 * s, stroke);
            painter.circle_filled(pt(12.0, 12.0), (1.7 * s).max(1.2), color);
            line((12.0, 2.5), (12.0, 6.2));
            line((12.0, 17.8), (12.0, 21.5));
            line((2.5, 12.0), (6.2, 12.0));
            line((17.8, 12.0), (21.5, 12.0));
        }
        Icon::Trophy => {
            poly(&[(6.0, 4.5), (18.0, 4.5), (17.5, 10.5), (12.0, 14.5), (6.5, 10.5), (6.0, 4.5)]);
            line((12.0, 14.5), (12.0, 19.0));
            line((8.0, 19.5), (16.0, 19.5));
            poly(&[(6.0, 6.5), (3.5, 6.5), (3.5, 9.5), (6.5, 10.5)]);
            poly(&[(18.0, 6.5), (20.5, 6.5), (20.5, 9.5), (17.5, 10.5)]);
        }
        Icon::Sliders => {
            for y in [6.5, 12.0, 17.5] {
                line((4.0, y), (20.0, y));
            }
            painter.circle_filled(pt(9.0, 6.5), (2.2 * s).max(1.5), color);
            painter.circle_filled(pt(15.5, 12.0), (2.2 * s).max(1.5), color);
            painter.circle_filled(pt(10.5, 17.5), (2.2 * s).max(1.5), color);
        }
        Icon::Search => {
            painter.circle_stroke(pt(10.5, 10.5), 6.2 * s, stroke);
            line((15.2, 15.2), (20.2, 20.2));
        }
        Icon::Bell => {
            poly(&[(6.0, 16.5), (6.5, 10.5), (8.5, 6.5), (12.0, 5.2), (15.5, 6.5), (17.5, 10.5), (18.0, 16.5)]);
            line((4.5, 16.5), (19.5, 16.5));
            painter.circle_filled(pt(12.0, 19.5), (1.5 * s).max(1.2), color);
        }
        Icon::Refresh => {
            arc(12.0, 12.0, 7.2, -0.55, 4.85, 16);
            poly(&[(16.5, 4.5), (18.2, 8.2), (14.2, 8.2)]);
        }
        Icon::LogOut => {
            poly(&[(10.0, 4.5), (5.0, 4.5), (5.0, 19.5), (10.0, 19.5)]);
            line((10.5, 12.0), (19.5, 12.0));
            poly(&[(15.8, 8.2), (19.5, 12.0), (15.8, 15.8)]);
        }
        Icon::Clock => {
            painter.circle_stroke(pt(12.0, 12.0), 8.2 * s, stroke);
            line((12.0, 7.2), (12.0, 12.0));
            line((12.0, 12.0), (15.8, 14.0));
        }
        Icon::Flame => {
            poly(&[
                (12.0, 3.5),
                (16.5, 9.2),
                (18.0, 13.8),
                (15.5, 18.5),
                (12.0, 20.0),
                (8.5, 18.5),
                (6.0, 13.8),
                (8.0, 9.5),
                (12.0, 3.5),
            ]);
        }
        Icon::Check => {
            poly(&[(5.0, 12.5), (9.8, 17.2), (19.2, 7.2)]);
        }
        Icon::Close => {
            line((6.0, 6.0), (18.0, 18.0));
            line((18.0, 6.0), (6.0, 18.0));
        }
        Icon::TrendUp => {
            poly(&[(3.5, 17.0), (9.5, 11.0), (13.5, 14.2), (20.2, 6.8)]);
            poly(&[(15.2, 6.8), (20.2, 6.8), (20.2, 11.8)]);
        }
        Icon::BarChart => {
            let cr = CornerRadius::same((1.5 * s).round().max(1.0) as u8);
            for (x, top) in [(5.0, 13.0), (10.5, 6.0), (16.0, 10.0)] {
                let r = Rect::from_min_max(pt(x, top), pt(x + 3.4, 19.5));
                painter.rect_filled(r, cr, color);
            }
        }
        Icon::List => {
            for y in [6.5, 12.0, 17.5] {
                painter.circle_filled(pt(4.8, y), (1.3 * s).max(1.1), color);
                line((8.8, y), (20.0, y));
            }
        }
        Icon::Pause => {
            let cr = CornerRadius::same((1.5 * s).round().max(1.0) as u8);
            painter.rect_filled(Rect::from_min_max(pt(6.2, 5.2), pt(10.0, 18.8)), cr, color);
            painter.rect_filled(Rect::from_min_max(pt(14.0, 5.2), pt(17.8, 18.8)), cr, color);
        }
        Icon::ArrowRight => {
            line((5.0, 12.0), (19.0, 12.0));
            poly(&[(13.5, 6.8), (19.0, 12.0), (13.5, 17.2)]);
        }
        Icon::ChevronLeft => {
            poly(&[(15.0, 5.8), (8.8, 12.0), (15.0, 18.2)]);
        }
        Icon::ChevronRight => {
            poly(&[(9.0, 5.8), (15.2, 12.0), (9.0, 18.2)]);
        }
        Icon::Command => {
            let r = 2.6 * s;
            for (x, y) in [(7.2, 7.2), (16.8, 7.2), (7.2, 16.8), (16.8, 16.8)] {
                painter.circle_stroke(pt(x, y), r, stroke);
            }
            painter.rect_stroke(
                Rect::from_min_max(pt(9.5, 9.5), pt(14.5, 14.5)),
                CornerRadius::ZERO,
                stroke,
                StrokeKind::Middle,
            );
        }
        Icon::Palette => {
            painter.circle_stroke(pt(12.0, 12.0), 8.2 * s, stroke);
            for (x, y) in [(8.5, 9.5), (12.0, 7.2), (15.8, 9.5), (9.0, 14.2)] {
                painter.circle_filled(pt(x, y), (1.35 * s).max(1.1), color);
            }
            painter.circle_stroke(pt(14.8, 14.8), 2.1 * s, stroke);
        }
        Icon::Sun => {
            painter.circle_stroke(pt(12.0, 12.0), 4.2 * s, stroke);
            line((12.0, 3.0), (12.0, 5.4));
            line((12.0, 18.6), (12.0, 21.0));
            line((3.0, 12.0), (5.4, 12.0));
            line((18.6, 12.0), (21.0, 12.0));
            line((5.6, 5.6), (7.3, 7.3));
            line((16.7, 16.7), (18.4, 18.4));
            line((18.4, 5.6), (16.7, 7.3));
            line((7.3, 16.7), (5.6, 18.4));
        }
        Icon::Moon => {
            arc(12.5, 12.0, 7.6, 0.72, 4.55, 13);
            arc(16.0, 10.6, 5.8, 1.45, 3.15, 9);
        }
        Icon::Sparkles => {
            poly(&[
                (12.0, 3.2),
                (13.9, 9.2),
                (19.8, 11.2),
                (13.9, 13.2),
                (12.0, 19.2),
                (10.1, 13.2),
                (4.2, 11.2),
                (10.1, 9.2),
                (12.0, 3.2),
            ]);
            line((18.5, 3.5), (18.5, 6.5));
            line((17.0, 5.0), (20.0, 5.0));
        }
        Icon::Download => {
            line((12.0, 3.8), (12.0, 15.2));
            poly(&[(7.2, 10.6), (12.0, 15.5), (16.8, 10.6)]);
            poly(&[(4.5, 16.5), (4.5, 19.5), (19.5, 19.5), (19.5, 16.5)]);
        }
    }
}

/// Allocates a square icon widget and paints `icon` inside it.
#[allow(dead_code)]
pub fn widget(ui: &mut egui::Ui, icon: Icon, size: f32, color: Color32) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    paint(&ui.painter_at(rect), icon, rect.center(), size, color);
    resp
}
