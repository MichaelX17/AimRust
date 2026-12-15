//! Ornate & sci-fi Valorant holographic sights:
//! Spectrum, Sentinels of Light, Oni, Araxys, RGX 11z Pro, and Neptune.

use bevy_egui::egui::{Stroke, epaint::Shape};

use super::SightCtx;

/// 7. Spectrum — vibrant magenta hexagonal brackets with 4 crisp white cardinal triangle pips.
pub(super) fn draw_spectrum(sc: &SightCtx<'_>) {
    let side = [
        (46.0, -104.0),
        (106.0, -104.0),
        (158.0, -52.0),
        (158.0, 52.0),
        (106.0, 104.0),
        (46.0, 104.0),
    ];
    for sign in [-1.0, 1.0] {
        sc.glow_path(sc.mirrored_x(&side, sign), false, 2.6, 6.2);
    }

    // 4 crisp white cardinal inward-pointing triangle pips
    let col = sc.accent_col(245.0);
    for tri in [
        vec![sc.pt(-7.0, -110.0), sc.pt(7.0, -110.0), sc.pt(0.0, -98.0)],
        vec![sc.pt(-7.0, 110.0), sc.pt(7.0, 110.0), sc.pt(0.0, 98.0)],
        vec![sc.pt(-172.0, -7.0), sc.pt(-172.0, 7.0), sc.pt(-160.0, 0.0)],
        vec![sc.pt(172.0, -7.0), sc.pt(172.0, 7.0), sc.pt(160.0, 0.0)],
    ] {
        sc.shadow_poly(&tri);
        sc.painter.add(Shape::convex_polygon(tri, col, Stroke::NONE));
    }
}

/// 8. Sentinels of Light — radiant gold double-layered crystalline brackets with side clasps.
pub(super) fn draw_sentinels_of_light(sc: &SightCtx<'_>) {
    let outer = [
        (54.0, -108.0),
        (124.0, -94.0),
        (156.0, -48.0),
        (156.0, 48.0),
        (124.0, 94.0),
        (54.0, 108.0),
    ];
    let inner = [
        (72.0, -94.0),
        (118.0, -82.0),
        (142.0, -44.0),
        (142.0, 44.0),
        (118.0, 82.0),
        (72.0, 94.0),
    ];
    for sign in [-1.0, 1.0] {
        sc.glow_path(sc.mirrored_x(&outer, sign), false, 2.5, 6.4);
        sc.accent_path(sc.mirrored_x(&inner, sign), false, 1.5, 3.6);
        // Crystalline triangular outer side clasp
        let clasp = vec![
            sc.pt(156.0 * sign, -22.0),
            sc.pt(178.0 * sign, 0.0),
            sc.pt(156.0 * sign, 22.0),
        ];
        sc.accent_path(clasp, false, 2.0, 4.8);
    }
}

/// 9. Oni — coral-crimson flared rectangular-organic frame with stylized corner horns.
pub(super) fn draw_oni(sc: &SightCtx<'_>) {
    let side = [
        (44.0, -102.0),
        (126.0, -102.0),
        (154.0, -74.0),
        (154.0, 74.0),
        (126.0, 102.0),
        (44.0, 102.0),
    ];
    for sign in [-1.0, 1.0] {
        sc.glow_path(sc.mirrored_x(&side, sign), false, 2.2, 5.5);
    }

    // Stylized Oni corner horn curls & inner glyph ticks
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let horn = vec![
            sc.pt(118.0 * sx, 92.0 * sy),
            sc.pt(142.0 * sx, 68.0 * sy),
            sc.pt(142.0 * sx, 44.0 * sy),
        ];
        sc.accent_path(horn, false, 1.5, 3.5);
        // Outer flared tip
        sc.glow_seg(
            sc.pt(140.0 * sx, 88.0 * sy),
            sc.pt(156.0 * sx, 98.0 * sy),
            1.8,
            4.2,
        );
    }
}

/// 10. Araxys — aggressive alien geometric segmented angular plates with sharp bevel cutouts.
pub(super) fn draw_araxys(sc: &SightCtx<'_>) {
    for sign in [-1.0, 1.0] {
        // Upper angular alien plate
        let upper = [
            (32.0, -106.0),
            (116.0, -106.0),
            (164.0, -58.0),
            (164.0, -18.0),
            (146.0, -36.0),
            (146.0, -54.0),
            (108.0, -92.0),
            (54.0, -92.0),
        ];
        sc.glow_path(sc.mirrored_x(&upper, sign), false, 2.2, 5.2);

        // Lower angular alien plate
        let lower: Vec<(f32, f32)> = upper.iter().map(|&(x, y)| (x, -y)).collect();
        sc.glow_path(sc.mirrored_x(&lower, sign), false, 2.2, 5.2);

        // Side floating bevel shard
        let shard = [
            (172.0, -14.0),
            (180.0, 0.0),
            (172.0, 14.0),
        ];
        sc.accent_path(sc.mirrored_x(&shard, sign), false, 1.8, 4.0);
    }
}

/// 11. RGX 11z Pro — crisp cyber-white/lavender dual-segment 45° angular tech brackets.
pub(super) fn draw_rgx(sc: &SightCtx<'_>) {
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        // Primary cyber corner bracket
        let pts = vec![
            sc.pt(28.0 * sx, 102.0 * sy),
            sc.pt(108.0 * sx, 102.0 * sy),
            sc.pt(152.0 * sx, 58.0 * sy),
            sc.pt(152.0 * sx, 16.0 * sy),
        ];
        sc.glow_path(pts, false, 2.4, 5.6);

        // LED accent step on the diagonal bevel
        sc.accent_seg(
            sc.pt(112.0 * sx, 94.0 * sy),
            sc.pt(144.0 * sx, 62.0 * sy),
            1.6,
            3.8,
        );
    }
}

/// 12. Neptune — nautical teal-cyan circular porthole arcs with twin hollow side rings.
pub(super) fn draw_neptune(sc: &SightCtx<'_>) {
    // Upper & lower circular porthole arcs
    let top_arc = sc.arc_pts((0.0, 0.0), (128.0, 114.0), -158.0, -22.0, 28);
    let bot_arc = sc.arc_pts((0.0, 0.0), (128.0, 114.0), 22.0, 158.0, 28);
    sc.glow_path(top_arc, false, 2.3, 5.5);
    sc.glow_path(bot_arc, false, 2.3, 5.5);

    // Inner subtle porthole ring segments
    let top_in = sc.arc_pts((0.0, 0.0), (118.0, 104.0), -144.0, -36.0, 20);
    let bot_in = sc.arc_pts((0.0, 0.0), (118.0, 104.0), 36.0, 144.0, 20);
    sc.accent_path(top_in, false, 1.2, 2.8);
    sc.accent_path(bot_in, false, 1.2, 2.8);

    // Twin hollow circular porthole rings on left & right sides
    let ring_r = 12.0 * sc.scale;
    for sign in [-1.0, 1.0] {
        let rc = sc.pt(130.0 * sign, 0.0);
        sc.shadow_circle_stroke(rc, ring_r, 2.0);
        sc.painter.circle_stroke(
            rc,
            ring_r,
            Stroke::new(4.5 * sc.stroke_scale, sc.primary_col(65.0)),
        );
        sc.painter.circle_stroke(
            rc,
            ring_r,
            Stroke::new(2.0 * sc.stroke_scale, sc.accent_col(240.0)),
        );
        // Short vertical connectors from rings toward arcs
        for sy in [-1.0, 1.0] {
            sc.glow_seg(
                sc.pt(130.0 * sign, 14.0 * sy),
                sc.pt(128.0 * sign, 34.0 * sy),
                1.8,
                4.0,
            );
        }
    }
}
