//! Classic iconic Valorant holographic sights:
//! Chamber HeadHunter, Prime, Reaver, Ion, Kuronami, and Radiant Pixel.

use bevy_egui::egui::{self, Stroke, epaint::Shape};

use super::SightCtx;

/// Chamber HeadHunter — golden stepped-octagon frame with outward side flanges,
/// soft violet-gold holographic aura, inner corner hairline, and left/right dot-matrix stipple.
pub(super) fn draw_chamber_headhunter(sc: &SightCtx<'_>) {
    let hw = 162.0; // outer middle side wall
    let sw = 148.0; // stepped upper/lower vertical side wall
    let tw = 118.0; // horizontal top/bottom half-width
    let hh = 110.0; // top/bottom half-height
    let ch_y = 80.0; // end of 45-deg corner chamfer
    let step_o = 56.0; // start of outward side flare
    let step_i = 42.0; // end of outward side flare (middle wall)

    let outer = vec![
        sc.pt(-tw, -hh),
        sc.pt(tw, -hh),
        sc.pt(sw, -ch_y),
        sc.pt(sw, -step_o),
        sc.pt(hw, -step_i),
        sc.pt(hw, step_i),
        sc.pt(sw, step_o),
        sc.pt(sw, ch_y),
        sc.pt(tw, hh),
        sc.pt(-tw, hh),
        sc.pt(-sw, ch_y),
        sc.pt(-sw, step_o),
        sc.pt(-hw, step_i),
        sc.pt(-hw, -step_i),
        sc.pt(-sw, -step_o),
        sc.pt(-sw, -ch_y),
    ];

    // Subtle signature Chamber violet-gold outer holographic aura behind the crisp amber frame
    sc.painter.add(Shape::closed_line(
        outer.clone(),
        Stroke::new(8.5 * sc.stroke_scale, sc.accent_col(36.0)),
    ));
    sc.glow_path(outer, true, 2.3, 5.2);

    // Delicate inner corner hairline echo (matches the recessed glass edge inside the frame)
    let inset = 8.0;
    let inner_stroke = Stroke::new(1.0 * sc.stroke_scale, sc.primary_col(72.0));
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let corner = vec![
            sc.pt((tw - 14.0) * sx, (hh - inset) * sy),
            sc.pt((tw - 2.0) * sx, (hh - inset) * sy),
            sc.pt((sw - inset) * sx, (ch_y - 2.0) * sy),
            sc.pt((sw - inset) * sx, (step_o + 2.0) * sy),
        ];
        sc.painter.add(Shape::line(corner, inner_stroke));
    }

    // Left & right inward-pointing triangular dot-matrix stipple accents
    let dot_r = 1.25 * sc.stroke_scale;
    for sign in [-1.0, 1.0] {
        // 4 columns tapering inward toward center: 7, 5, 3, 1 dots
        for (col_idx, count) in [7i32, 5, 3, 1].into_iter().enumerate() {
            let x = (hw - 12.0 - col_idx as f32 * 6.5) * sign;
            let half_span = (count - 1) as f32 * 0.5;
            let dot_alpha = 135.0 - col_idx as f32 * 22.0;
            let col = sc.primary_col(dot_alpha);
            for i in 0..count {
                let y = (i as f32 - half_span) * 6.5;
                let pos = sc.pt(x, y);
                if sc.drop_shadow {
                    sc.painter.circle_filled(
                        pos + sc.shadow_offset() * 0.5,
                        dot_r + 0.5 * sc.stroke_scale,
                        sc.shadow_col(140.0),
                    );
                }
                sc.painter.circle_filled(pos, dot_r, col);
            }
        }
    }
}

/// 2. Prime — crisp golden chamfered octagon with split top/bottom double accent bars.
pub(super) fn draw_prime(sc: &SightCtx<'_>) {
    // Open left & right chamfered brackets with clean top/bottom gap
    let side = [
        (58.0, -104.0),
        (124.0, -104.0),
        (164.0, -64.0),
        (164.0, -18.0),
        (154.0, -10.0),
        (154.0, 10.0),
        (164.0, 18.0),
        (164.0, 64.0),
        (124.0, 104.0),
        (58.0, 104.0),
    ];
    for sign in [-1.0, 1.0] {
        sc.glow_path(sc.mirrored_x(&side, sign), false, 2.3, 5.2);
    }

    // Floating center top & bottom Prime accent bars
    for sy in [-1.0, 1.0] {
        sc.accent_seg(sc.pt(-42.0, sy * 104.0), sc.pt(42.0, sy * 104.0), 2.4, 5.4);
        sc.glow_seg(sc.pt(-24.0, sy * 112.0), sc.pt(24.0, sy * 112.0), 1.6, 3.6);
    }
}

/// 3. Reaver — gothic dark-violet concave curved brackets with 4 hollow diamond pips.
pub(super) fn draw_reaver(sc: &SightCtx<'_>) {
    // Four gothic concave corner arches curving inward toward the 4 diamond pips
    let corner = [
        (16.0, -108.0),
        (82.0, -102.0),
        (126.0, -78.0),
        (146.0, -18.0),
    ];
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let pts = corner.iter().map(|&(x, y)| sc.pt(x * sx, y * sy)).collect();
        sc.glow_path(pts, false, 2.2, 5.4);
        // Subtle gothic barb flare at each diagonal corner
        sc.glow_seg(
            sc.pt(126.0 * sx, -78.0 * sy),
            sc.pt(138.0 * sx, -90.0 * sy),
            1.6,
            3.8,
        );
    }

    // 4 hollow diamond pips at N, S, E, W
    sc.diamond(0.0, -108.0, 7.0, 10.0, false, true);
    sc.diamond(0.0, 108.0, 7.0, 10.0, false, true);
    sc.diamond(-148.0, 0.0, 10.0, 7.0, false, true);
    sc.diamond(148.0, 0.0, 10.0, 7.0, false, true);
}

/// 4. Ion — ultra-clean luminous cyan-white full circular ring with soft outer bloom.
pub(super) fn draw_ion(sc: &SightCtx<'_>) {
    let r = 114.0 * sc.scale;
    sc.shadow_circle_stroke(sc.center, r, 2.4);
    // Soft multi-layer bloom
    sc.painter.circle_stroke(
        sc.center,
        r,
        Stroke::new(9.0 * sc.stroke_scale, sc.primary_col(32.0)),
    );
    sc.painter.circle_stroke(
        sc.center,
        r,
        Stroke::new(5.0 * sc.stroke_scale, sc.primary_col(85.0)),
    );
    sc.painter.circle_stroke(
        sc.center,
        r,
        Stroke::new(2.2 * sc.stroke_scale, sc.accent_col(245.0)),
    );
    // Subtle inner hairline ring
    sc.painter.circle_stroke(
        sc.center,
        r - 5.0 * sc.scale,
        Stroke::new(1.0 * sc.stroke_scale, sc.primary_col(110.0)),
    );
}

/// 5. Kuronami — sleek emerald-teal twin calligraphic crescent-blade swooshes.
pub(super) fn draw_kuronami(sc: &SightCtx<'_>) {
    // Left and right sweeping crescent arcs with tapered blade tips
    let left_arc = sc.arc_pts((0.0, 0.0), (122.0, 114.0), 112.0, 248.0, 28);
    let right_arc = sc.arc_pts((0.0, 0.0), (122.0, 114.0), -68.0, 68.0, 28);
    sc.glow_path(left_arc, false, 2.8, 6.8);
    sc.glow_path(right_arc, false, 2.8, 6.8);

    // Inner twin calligraphic whisper arcs
    let left_inner = sc.arc_pts((0.0, 0.0), (112.0, 104.0), 124.0, 236.0, 20);
    let right_inner = sc.arc_pts((0.0, 0.0), (112.0, 104.0), -56.0, 56.0, 20);
    sc.accent_path(left_inner, false, 1.4, 3.2);
    sc.accent_path(right_inner, false, 1.4, 3.2);

    // Sweeping blade tail flares at top-left and bottom-right
    for (sx, sy) in [(-1.0, -1.0), (1.0, 1.0)] {
        sc.accent_seg(
            sc.pt(45.0 * sx, 106.0 * sy),
            sc.pt(24.0 * sx, 122.0 * sy),
            2.0,
            4.5,
        );
    }
}

/// 6. Radiant Pixel — arcade pixel-stepped staircase brackets (Radiant Entertainment System).
pub(super) fn draw_radiant_pixel(sc: &SightCtx<'_>) {
    // Staircase pixel bracket blocks along left and right sides
    let blocks: &[(f32, f32)] = &[
        // Top horizontal pixels
        (56.0, -104.0),
        (72.0, -104.0),
        (88.0, -104.0),
        (104.0, -104.0),
        // Upper staircase corner
        (120.0, -88.0),
        (136.0, -72.0),
        // Vertical side pixels
        (152.0, -56.0),
        (152.0, -40.0),
        (152.0, -24.0),
        (152.0, 24.0),
        (152.0, 40.0),
        (152.0, 56.0),
        // Lower staircase corner
        (136.0, 72.0),
        (120.0, 88.0),
        // Bottom horizontal pixels
        (104.0, 104.0),
        (88.0, 104.0),
        (72.0, 104.0),
        (56.0, 104.0),
    ];
    let half = 5.4 * sc.scale;
    let glow_pad = 2.4 * sc.stroke_scale;

    for sign in [-1.0, 1.0] {
        for &(bx, by) in blocks {
            let c = sc.pt(bx * sign, by);
            sc.shadow_rect(c, half);
            let glow_rect = egui::Rect::from_center_size(
                c,
                egui::vec2((half + glow_pad) * 2.0, (half + glow_pad) * 2.0),
            );
            let core_rect = egui::Rect::from_center_size(c, egui::vec2(half * 2.0, half * 2.0));
            sc.painter.add(Shape::rect_filled(glow_rect, 1.0, sc.primary_col(58.0)));
            sc.painter.add(Shape::rect_filled(core_rect, 1.0, sc.primary_col(230.0)));
        }
    }
}
