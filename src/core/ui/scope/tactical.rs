//! Organic, floral & tactical Valorant holographic sights:
//! Gaia's Vengeance, Mystbloom, Protocol Tactical, Singularity, Chronovoid, and Recon Node.

use bevy_egui::egui::Stroke;

use super::SightCtx;

/// 13. Gaia's Vengeance — crystalline circular frame with 4 inward-pointing cardinal thorn ticks.
pub(super) fn draw_gaias_vengeance(sc: &SightCtx<'_>) {
    // 4 segmented organic circular arcs leaving slight crystal gaps at the 4 cardinals
    for (start, end) in [(12.0, 78.0), (102.0, 168.0), (192.0, 258.0), (282.0, 348.0)] {
        let arc = sc.arc_pts((0.0, 0.0), (118.0, 118.0), start, end, 18);
        sc.glow_path(arc, false, 2.4, 5.8);
    }

    // 4 sharp inward-pointing crystalline thorns at N, S, E, W
    sc.accent_seg(sc.pt(0.0, -126.0), sc.pt(0.0, -92.0), 2.2, 5.0);
    sc.accent_seg(sc.pt(0.0, 126.0), sc.pt(0.0, 92.0), 2.2, 5.0);
    sc.accent_seg(sc.pt(-126.0, 0.0), sc.pt(-92.0, 0.0), 2.2, 5.0);
    sc.accent_seg(sc.pt(126.0, 0.0), sc.pt(92.0, 0.0), 2.2, 5.0);
}

/// 14. Mystbloom — delicate rose-ivory circular ring crowned with symmetrical lotus petals.
pub(super) fn draw_mystbloom(sc: &SightCtx<'_>) {
    // Left & right graceful circular arcs
    let left = sc.arc_pts((0.0, 0.0), (126.0, 112.0), 110.0, 250.0, 26);
    let right = sc.arc_pts((0.0, 0.0), (126.0, 112.0), -70.0, 70.0, 26);
    sc.glow_path(left, false, 2.0, 4.8);
    sc.glow_path(right, false, 2.0, 4.8);

    // Symmetrical lotus petal filigree crowns at top and bottom
    for sy in [-1.0, 1.0] {
        // Center upright petal
        let center_petal = vec![
            sc.pt(0.0, 94.0 * sy),
            sc.pt(-10.0, 112.0 * sy),
            sc.pt(0.0, 126.0 * sy),
            sc.pt(10.0, 112.0 * sy),
        ];
        sc.accent_path(center_petal, true, 1.6, 3.8);

        // Left & right sweeping side petals
        for sx in [-1.0, 1.0] {
            let side_petal = vec![
                sc.pt(12.0 * sx, 108.0 * sy),
                sc.pt(32.0 * sx, 118.0 * sy),
                sc.pt(44.0 * sx, 104.0 * sy),
                sc.pt(26.0 * sx, 98.0 * sy),
            ];
            sc.glow_path(side_petal, false, 1.5, 3.6);
        }
    }
}

/// 15. Protocol Tactical — neon-green stadium/pill rangefinder frame with stadia crossbars.
pub(super) fn draw_protocol_tactical(sc: &SightCtx<'_>) {
    // Rounded stadium / pill outline built from left/right arcs + top/bottom straights
    let mut pts = Vec::with_capacity(42);
    pts.extend(sc.arc_pts((74.0, 0.0), (88.0, 102.0), -90.0, 90.0, 18));
    pts.extend(sc.arc_pts((-74.0, 0.0), (88.0, 102.0), 90.0, 270.0, 18));
    sc.glow_path(pts, true, 2.2, 5.2);

    // Horizontal & vertical stadia rangefinder crossbars extending through the frame
    sc.glow_seg(sc.pt(-186.0, 0.0), sc.pt(-126.0, 0.0), 2.0, 4.5);
    sc.glow_seg(sc.pt(126.0, 0.0), sc.pt(186.0, 0.0), 2.0, 4.5);
    sc.glow_seg(sc.pt(0.0, -118.0), sc.pt(0.0, -84.0), 2.0, 4.5);
    sc.glow_seg(sc.pt(0.0, 84.0), sc.pt(0.0, 118.0), 2.0, 4.5);

    // Fine rangefinder hash ticks along horizontal axis
    let tick = Stroke::new(1.4 * sc.stroke_scale, sc.accent_col(185.0));
    for x in [-148.0, -138.0, 138.0, 148.0] {
        sc.painter.line_segment([sc.pt(x, -5.0), sc.pt(x, 5.0)], tick);
    }
}

/// 16. Singularity — minimalist 4 diagonal laser corner slashes with crisp core glow.
pub(super) fn draw_singularity(sc: &SightCtx<'_>) {
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        // Sharp diagonal energy slash
        sc.glow_seg(
            sc.pt(56.0 * sx, 108.0 * sy),
            sc.pt(142.0 * sx, 62.0 * sy),
            2.8,
            7.0,
        );
        sc.accent_seg(
            sc.pt(68.0 * sx, 102.0 * sy),
            sc.pt(130.0 * sx, 68.0 * sy),
            1.4,
            3.0,
        );
    }
}

/// 17. Chronovoid — electric-blue radiant double-halo glowing energy ring.
pub(super) fn draw_chronovoid(sc: &SightCtx<'_>) {
    let r = 116.0 * sc.scale;
    sc.shadow_circle_stroke(sc.center, r, 3.0);
    // Deep radiant outer aura
    sc.painter.circle_stroke(
        sc.center,
        r,
        Stroke::new(13.0 * sc.stroke_scale, sc.primary_col(26.0)),
    );
    sc.painter.circle_stroke(
        sc.center,
        r,
        Stroke::new(7.5 * sc.stroke_scale, sc.primary_col(75.0)),
    );
    sc.painter.circle_stroke(
        sc.center,
        r,
        Stroke::new(3.0 * sc.stroke_scale, sc.primary_col(230.0)),
    );
    // Razor-sharp inner white-hot core ring
    sc.painter.circle_stroke(
        sc.center,
        r - 1.5 * sc.scale,
        Stroke::new(1.4 * sc.stroke_scale, sc.accent_col(250.0)),
    );
}

/// 18. Recon Node — neon-green minimalist brackets anchored by 4 hollow circular corner nodes.
pub(super) fn draw_recon_node(sc: &SightCtx<'_>) {
    let node_r = 6.5 * sc.scale;
    let nx = 114.0;
    let ny = 96.0;

    // 4 hollow circular corner nodes
    for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let nc = sc.pt(nx * sx, ny * sy);
        sc.shadow_circle_stroke(nc, node_r, 2.0);
        sc.painter.circle_stroke(
            nc,
            node_r,
            Stroke::new(4.2 * sc.stroke_scale, sc.primary_col(65.0)),
        );
        sc.painter.circle_stroke(
            nc,
            node_r,
            Stroke::new(2.0 * sc.stroke_scale, sc.primary_col(235.0)),
        );

        // Horizontal arms extending inward from each corner node
        sc.glow_seg(
            sc.pt((nx - 8.0) * sx, ny * sy),
            sc.pt(32.0 * sx, ny * sy),
            2.0,
            4.8,
        );
        // Short vertical arm extending toward horizontal midline
        sc.glow_seg(
            sc.pt(nx * sx, (ny - 8.0) * sy),
            sc.pt(nx * sx, 44.0 * sy),
            2.0,
            4.8,
        );
    }

    // Cardinal side ticks
    sc.accent_seg(sc.pt(-146.0, 0.0), sc.pt(-120.0, 0.0), 1.8, 4.0);
    sc.accent_seg(sc.pt(120.0, 0.0), sc.pt(146.0, 0.0), 1.8, 4.0);
}
