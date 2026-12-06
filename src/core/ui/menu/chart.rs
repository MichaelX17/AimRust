//! Reusable chart primitives: smoothing, gradient fills, glow lines, grid, tooltip.

use bevy_egui::egui::{self, Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, Vec2};

use crate::core::ui::{theme, widgets};

/// Plot area inside a chart rect (room for y labels left, x labels below).
/// Always guarantees `min.x <= max.x` and `min.y <= max.y` so clamping never panics.
pub fn plot_rect(rect: Rect, left_pad: f32) -> Rect {
    let min_x = (rect.left() + left_pad).min(rect.right());
    let max_x = (rect.right() - 10.0).max(min_x);
    let min_y = (rect.top() + 6.0).min(rect.bottom());
    let max_y = (rect.bottom() - 20.0).max(min_y);
    Rect::from_min_max(Pos2::new(min_x, min_y), Pos2::new(max_x, max_y))
}

/// Catmull-Rom spline through `pts`, `steps` samples per segment.
pub fn smooth(pts: &[Pos2], steps: usize) -> Vec<Pos2> {
    let n = pts.len();
    if n < 3 {
        return pts.to_vec();
    }
    let mut out = Vec::with_capacity(n * steps);
    for i in 0..n - 1 {
        let p0 = pts[i.saturating_sub(1)];
        let (p1, p2) = (pts[i], pts[i + 1]);
        let p3 = pts[(i + 2).min(n - 1)];
        for s in 0..steps {
            let t = s as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            let f = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b
                    + (-a + c) * t
                    + (2.0 * a - 5.0 * b + 4.0 * c - d) * t2
                    + (-a + 3.0 * b - 3.0 * c + d) * t3)
            };
            out.push(Pos2::new(f(p0.x, p1.x, p2.x, p3.x), f(p0.y, p1.y, p2.y, p3.y)));
        }
    }
    out.push(pts[n - 1]);
    out
}

/// Vertical gradient under a curve, from `top` (at the curve) to `bottom` (baseline).
pub fn area_fill(painter: &Painter, curve: &[Pos2], baseline: f32, top: Color32, bottom: Color32) {
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve(curve.len() * 2);
    mesh.indices.reserve(curve.len().saturating_sub(1) * 6);
    for (i, p) in curve.iter().enumerate() {
        mesh.colored_vertex(*p, top);
        mesh.colored_vertex(Pos2::new(p.x, baseline), bottom);
        if i > 0 {
            let b = ((i - 1) * 2) as u32;
            mesh.add_triangle(b, b + 1, b + 2);
            mesh.add_triangle(b + 1, b + 3, b + 2);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Curve with a soft glow underneath.
pub fn glow_line(painter: &Painter, curve: Vec<Pos2>, color: Color32, width: f32) {
    painter.add(egui::Shape::line(
        curve.clone(),
        Stroke::new(width + 4.0, color.gamma_multiply(0.14)),
    ));
    painter.add(egui::Shape::line(curve, Stroke::new(width, color)));
}

/// Horizontal gridlines with right-aligned y labels (top to bottom), optional
/// vertical gridlines and centered x labels.
pub fn grid<Y: AsRef<str>, X: AsRef<str>>(
    painter: &Painter,
    plot: Rect,
    y_labels: &[Y],
    x_labels: &[X],
    vertical: bool,
) {
    let label_color = widgets::text_subtle();
    let rows = y_labels.len().max(2) - 1;
    for (i, label) in y_labels.iter().enumerate() {
        let y = plot.top() + plot.height() * i as f32 / rows as f32;
        painter.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(1.0, widgets::grid()),
        );
        painter.text(
            Pos2::new(plot.left() - 8.0, y),
            Align2::RIGHT_CENTER,
            label.as_ref(),
            FontId::monospace(10.5),
            label_color,
        );
    }
    let count = x_labels.len();
    let cols = count.max(2) - 1;
    for (i, label) in x_labels.iter().enumerate() {
        let x = if count == 1 {
            plot.center().x
        } else {
            plot.left() + plot.width() * i as f32 / cols as f32
        };
        if vertical {
            painter.line_segment(
                [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
                Stroke::new(1.0, widgets::grid().gamma_multiply(0.7)),
            );
        }
        let align = if count <= 1 {
            Align2::CENTER_TOP
        } else if i == 0 {
            Align2::LEFT_TOP
        } else if i + 1 == count {
            Align2::RIGHT_TOP
        } else {
            Align2::CENTER_TOP
        };
        painter.text(
            Pos2::new(x, plot.bottom() + 5.0),
            align,
            label.as_ref(),
            FontId::monospace(10.5),
            label_color,
        );
    }
}

/// Round axis maximum up to a "nice" value (1, 1.5, 2, 2.5, 3, 4, 5, 7.5 × 10^k).
pub fn nice_max(value: f32) -> f32 {
    let value = value.max(1.0);
    let mag = 10f32.powf(value.log10().floor());
    for f in [1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 7.5, 10.0] {
        if value <= f * mag {
            return f * mag;
        }
    }
    10.0 * mag
}

/// 100000 -> "100k", 2500 -> "2.5k", 750 -> "750".
pub fn axis_value(value: f32) -> String {
    if value >= 1000.0 {
        let k = value / 1000.0;
        if (k - k.round()).abs() < 0.05 {
            format!("{}k", k.round() as i64)
        } else {
            format!("{k:.1}k")
        }
    } else {
        format!("{}", value.round() as i64)
    }
}

/// `count` labels from `max` down to 0.
pub fn y_scale(max: f32, count: usize, fmt: impl Fn(f32) -> String) -> Vec<String> {
    let rows = count.max(2) - 1;
    (0..count).map(|i| fmt(max * (1.0 - i as f32 / rows as f32))).collect()
}

/// Glowing node + cyan-bordered tooltip pill centered above it.
pub fn node_with_tooltip(painter: &Painter, node: Pos2, bounds: Rect, text: &str, delta: Option<(String, bool)>) {
    painter.line_segment(
        [node, Pos2::new(node.x, bounds.bottom())],
        Stroke::new(1.0, widgets::accent_cyan().gamma_multiply(0.45)),
    );
    painter.circle_filled(node, 8.0, widgets::accent_cyan_glow().gamma_multiply(0.25));
    painter.circle_filled(node, 4.5, theme::chart_line());
    painter.circle_stroke(node, 4.5, Stroke::new(1.5, widgets::accent_cyan()));

    let size = Vec2::new(88.0, if delta.is_some() { 40.0 } else { 24.0 });
    let half = size.x * 0.5;
    // Keep the pill inside the chart horizontally while the tip stays on the node.
    let min_cx = bounds.left() + half;
    let max_cx = bounds.right() - half;
    let cx = if min_cx <= max_cx {
        node.x.clamp(min_cx, max_cx)
    } else {
        bounds.center().x
    };
    let bottom = (node.y - 12.0).max(bounds.top() + size.y);
    let pill = Rect::from_min_size(Pos2::new(cx - half, bottom - size.y), size);
    let fill = widgets::surface_hover();
    let border = Stroke::new(1.0, theme::border_hover());
    painter.rect_filled(pill, egui::CornerRadius::same(7), fill);
    painter.rect_stroke(pill, egui::CornerRadius::same(7), border, egui::StrokeKind::Inside);
    painter.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(node.x - 5.0, pill.bottom() - 1.0),
            Pos2::new(node.x + 5.0, pill.bottom() - 1.0),
            Pos2::new(node.x, pill.bottom() + 5.0),
        ],
        fill,
        border,
    ));
    let text_y = if delta.is_some() { pill.top() + 12.5 } else { pill.center().y };
    painter.text(
        Pos2::new(pill.center().x, text_y),
        Align2::CENTER_CENTER,
        text,
        FontId::monospace(12.5),
        widgets::text(),
    );
    if let Some((delta, positive)) = delta {
        let color = if positive { widgets::positive() } else { widgets::negative() };
        painter.text(
            Pos2::new(pill.center().x, pill.bottom() - 11.5),
            Align2::CENTER_CENTER,
            delta,
            FontId::monospace(10.5),
            color,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plot_rect_never_inverts_on_tiny_rects() {
        let tiny = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(4.0, 4.0));
        let plot = plot_rect(tiny, 44.0);
        assert!(plot.left() <= plot.right());
        assert!(plot.top() <= plot.bottom());
        let clamped = 5.0_f32.clamp(plot.top(), plot.bottom());
        assert!(clamped.is_finite());
    }
}
