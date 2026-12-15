//! Shared vector drawing context and holographic drop-shadow primitives for ADS sights.

use bevy_egui::egui::{self, Color32, Pos2, Rect, Stroke, Vec2, epaint::Shape, vec2};

/// Shared drawing context and vector primitives for holographic ADS sights.
pub(super) struct SightCtx<'a> {
    pub painter: &'a egui::Painter,
    pub center: Pos2,
    pub scale: f32,
    pub stroke_scale: f32,
    pub alpha: f32,
    pub primary: [u8; 3],
    pub accent: [u8; 3],
    pub drop_shadow: bool,
    pub shadow_alpha: f32,
}

impl SightCtx<'_> {
    #[inline]
    pub fn pt(&self, dx: f32, dy: f32) -> Pos2 {
        Pos2::new(
            self.center.x + dx * self.scale,
            self.center.y + dy * self.scale,
        )
    }

    #[inline]
    pub fn primary_col(&self, a: f32) -> Color32 {
        Color32::from_rgba_unmultiplied(
            self.primary[0],
            self.primary[1],
            self.primary[2],
            (a * self.alpha).clamp(0.0, 255.0) as u8,
        )
    }

    #[inline]
    pub fn accent_col(&self, a: f32) -> Color32 {
        Color32::from_rgba_unmultiplied(
            self.accent[0],
            self.accent[1],
            self.accent[2],
            (a * self.alpha).clamp(0.0, 255.0) as u8,
        )
    }

    #[inline]
    pub fn shadow_col(&self, a: f32) -> Color32 {
        Color32::from_rgba_unmultiplied(
            6,
            8,
            12,
            (a * self.shadow_alpha).clamp(0.0, 255.0) as u8,
        )
    }

    #[inline]
    pub fn shadow_offset(&self) -> Vec2 {
        vec2(1.4 * self.stroke_scale, 1.8 * self.stroke_scale)
    }

    fn offset_pts(&self, pts: &[Pos2]) -> Vec<Pos2> {
        let off = self.shadow_offset();
        pts.iter().map(|&p| p + off).collect()
    }

    /// Draws a polyline with optional dark drop shadow, soft bloom, and crisp bright core.
    pub fn glow_path(&self, pts: Vec<Pos2>, closed: bool, core_w: f32, glow_w: f32) {
        if self.drop_shadow {
            let s_pts = self.offset_pts(&pts);
            let s_stroke = Stroke::new((core_w + 2.4) * self.stroke_scale, self.shadow_col(230.0));
            self.painter.add(if closed {
                Shape::closed_line(s_pts, s_stroke)
            } else {
                Shape::line(s_pts, s_stroke)
            });
        }
        let glow = Stroke::new(glow_w * self.stroke_scale, self.primary_col(62.0));
        let core = Stroke::new(core_w * self.stroke_scale, self.primary_col(232.0));
        if closed {
            self.painter.add(Shape::closed_line(pts.clone(), glow));
            self.painter.add(Shape::closed_line(pts, core));
        } else {
            self.painter.add(Shape::line(pts.clone(), glow));
            self.painter.add(Shape::line(pts, core));
        }
    }

    /// Draws a polyline using the secondary accent color with optional drop shadow & glow.
    pub fn accent_path(&self, pts: Vec<Pos2>, closed: bool, core_w: f32, glow_w: f32) {
        if self.drop_shadow {
            let s_pts = self.offset_pts(&pts);
            let s_stroke = Stroke::new((core_w + 2.2) * self.stroke_scale, self.shadow_col(220.0));
            self.painter.add(if closed {
                Shape::closed_line(s_pts, s_stroke)
            } else {
                Shape::line(s_pts, s_stroke)
            });
        }
        let glow = Stroke::new(glow_w * self.stroke_scale, self.accent_col(70.0));
        let core = Stroke::new(core_w * self.stroke_scale, self.accent_col(235.0));
        if closed {
            self.painter.add(Shape::closed_line(pts.clone(), glow));
            self.painter.add(Shape::closed_line(pts, core));
        } else {
            self.painter.add(Shape::line(pts.clone(), glow));
            self.painter.add(Shape::line(pts, core));
        }
    }

    /// Draws a single primary line segment with optional drop shadow & bloom.
    pub fn glow_seg(&self, a: Pos2, b: Pos2, core_w: f32, glow_w: f32) {
        if self.drop_shadow {
            let off = self.shadow_offset();
            self.painter.line_segment(
                [a + off, b + off],
                Stroke::new((core_w + 2.4) * self.stroke_scale, self.shadow_col(230.0)),
            );
        }
        self.painter.line_segment(
            [a, b],
            Stroke::new(glow_w * self.stroke_scale, self.primary_col(60.0)),
        );
        self.painter.line_segment(
            [a, b],
            Stroke::new(core_w * self.stroke_scale, self.primary_col(230.0)),
        );
    }

    /// Draws a single accent line segment with optional drop shadow & bloom.
    pub fn accent_seg(&self, a: Pos2, b: Pos2, core_w: f32, glow_w: f32) {
        if self.drop_shadow {
            let off = self.shadow_offset();
            self.painter.line_segment(
                [a + off, b + off],
                Stroke::new((core_w + 2.2) * self.stroke_scale, self.shadow_col(220.0)),
            );
        }
        self.painter.line_segment(
            [a, b],
            Stroke::new(glow_w * self.stroke_scale, self.accent_col(68.0)),
        );
        self.painter.line_segment(
            [a, b],
            Stroke::new(core_w * self.stroke_scale, self.accent_col(235.0)),
        );
    }

    /// Draws a circle stroke with optional drop shadow underneath.
    pub fn shadow_circle_stroke(&self, center: Pos2, radius: f32, width: f32) {
        if self.drop_shadow {
            self.painter.circle_stroke(
                center + self.shadow_offset(),
                radius,
                Stroke::new((width + 2.4) * self.stroke_scale, self.shadow_col(230.0)),
            );
        }
    }

    /// Draws a filled convex polygon with optional drop shadow underneath.
    pub fn shadow_poly(&self, pts: &[Pos2]) {
        if self.drop_shadow {
            self.painter.add(Shape::convex_polygon(
                self.offset_pts(pts),
                self.shadow_col(225.0),
                Stroke::NONE,
            ));
        }
    }

    /// Draws a filled square pixel block with optional drop shadow underneath.
    pub fn shadow_rect(&self, center: Pos2, half: f32) {
        if self.drop_shadow {
            let r = Rect::from_center_size(
                center + self.shadow_offset(),
                vec2(
                    (half + 1.2 * self.stroke_scale) * 2.0,
                    (half + 1.2 * self.stroke_scale) * 2.0,
                ),
            );
            self.painter
                .add(Shape::rect_filled(r, 1.0, self.shadow_col(220.0)));
        }
    }

    /// Samples an elliptical arc in degrees (0° = right, 90° = down, -90° = up).
    pub fn arc_pts(
        &self,
        origin: (f32, f32),
        radii: (f32, f32),
        start_deg: f32,
        end_deg: f32,
        steps: usize,
    ) -> Vec<Pos2> {
        let (ox, oy) = origin;
        let (rx, ry) = radii;
        let n = steps.max(2);
        let mut pts = Vec::with_capacity(n + 1);
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let rad = (start_deg + (end_deg - start_deg) * t).to_radians();
            pts.push(self.pt(ox + rx * rad.cos(), oy + ry * rad.sin()));
        }
        pts
    }

    /// Draws a hollow or filled diamond pip centered at `(ox, oy)`.
    pub fn diamond(&self, ox: f32, oy: f32, rx: f32, ry: f32, filled: bool, use_accent: bool) {
        let pts = vec![
            self.pt(ox, oy - ry),
            self.pt(ox + rx, oy),
            self.pt(ox, oy + ry),
            self.pt(ox - rx, oy),
        ];
        if filled {
            self.shadow_poly(&pts);
            let col = if use_accent {
                self.accent_col(240.0)
            } else {
                self.primary_col(235.0)
            };
            self.painter.add(Shape::convex_polygon(pts, col, Stroke::NONE));
        } else if use_accent {
            self.accent_path(pts, true, 1.6, 3.6);
        } else {
            self.glow_path(pts, true, 1.6, 3.6);
        }
    }

    /// Mirrors a polyline horizontally (`x -> -x`) to build left/right symmetric brackets.
    pub fn mirrored_x(&self, coords: &[(f32, f32)], sign: f32) -> Vec<Pos2> {
        coords.iter().map(|&(x, y)| self.pt(x * sign, y)).collect()
    }
}
