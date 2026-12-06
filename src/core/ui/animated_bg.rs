//! Procedural animated blurry background renderer inspired by drifting Gaussian light clouds.
//!
//! Renders an edge-free, hardware-interpolated `egui::Mesh` grid of slowly rising and
//! swaying soft-blurred color pools over the active Dark or Light base canvas, with zero
//! per-frame texture uploads or allocations beyond the vertex/index buffer.

use std::f32::consts::PI;

use bevy_egui::egui::{self, Color32, Rect, pos2};

const FULL_COLS: usize = 36;
const FULL_ROWS: usize = 20;
const PREVIEW_COLS: usize = 16;
const PREVIEW_ROWS: usize = 8;

/// Paints the full-screen animated blurry background and requests continuous repaints.
pub fn paint_animated_background(
    ctx: &egui::Context,
    painter: &egui::Painter,
    rect: Rect,
    base_bg: Color32,
    tint: Color32,
    dark_mode: bool,
) {
    paint_grid(
        ctx,
        painter,
        rect,
        base_bg,
        tint,
        dark_mode,
        FULL_COLS,
        FULL_ROWS,
        false,
    );
}

/// Paints a compact live animated preview thumbnail for the Appearance mode selector card.
pub fn paint_animated_preview(
    ctx: &egui::Context,
    painter: &egui::Painter,
    rect: Rect,
    base_bg: Color32,
    tint: Color32,
    dark_mode: bool,
) {
    paint_grid(
        ctx,
        painter,
        rect,
        base_bg,
        tint,
        dark_mode,
        PREVIEW_COLS,
        PREVIEW_ROWS,
        true,
    );
}

#[derive(Clone, Copy)]
struct FlareBlob {
    cx: f32,
    cy: f32,
    inv_2rx2: f32,
    inv_2ry2: f32,
    weight: f32,
    color: [f32; 3],
    core_color: [f32; 3],
}

#[allow(clippy::too_many_arguments)]
fn paint_grid(
    ctx: &egui::Context,
    painter: &egui::Painter,
    rect: Rect,
    base_bg: Color32,
    tint: Color32,
    dark_mode: bool,
    cols: usize,
    rows: usize,
    is_preview: bool,
) {
    if rect.width() <= 1.0 || rect.height() <= 1.0 {
        return;
    }
    ctx.request_repaint();

    let t = ctx.input(|i| i.time) as f32;
    let (primary, luminous) = derive_flare_tones(tint);
    let flares = evaluate_flares(t, primary, luminous);
    let base = to_rgb_f32(base_bg);

    // Keep the base strictly identical to the active Dark or Light theme background (`pal.bg`)
    // so open areas remain pure theme canvas while blurry flares drift and mix into it.
    let peak_mix = if dark_mode {
        if is_preview { 0.68 } else { 0.56 }
    } else if is_preview {
        0.58
    } else {
        0.46
    };

    let vx = cols + 1;
    let vy = rows + 1;
    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve(vx * vy);
    mesh.indices.reserve(cols * rows * 6);

    let inv_cols = 1.0 / cols as f32;
    let inv_rows = 1.0 / rows as f32;

    for row in 0..vy {
        let v = row as f32 * inv_rows;
        let y = rect.top() + v * rect.height();
        for col in 0..vx {
            let u = col as f32 * inv_cols;
            let x = rect.left() + u * rect.width();
            let c = sample_field(u, v, base, &flares, dark_mode, peak_mix);
            mesh.colored_vertex(pos2(x, y), c);
        }
    }

    for row in 0..rows {
        let row_start = (row * vx) as u32;
        let next_row = ((row + 1) * vx) as u32;
        for col in 0..cols {
            let c = col as u32;
            let tl = row_start + c;
            let tr = tl + 1;
            let bl = next_row + c;
            let br = bl + 1;
            mesh.add_triangle(tl, tr, br);
            mesh.add_triangle(tl, br, bl);
        }
    }

    painter.add(egui::Shape::mesh(mesh));
}

fn evaluate_flares(t: f32, primary: [f32; 3], luminous: [f32; 3]) -> [FlareBlob; 4] {
    // Two slowly rising buoyant flares with seamless edge fade envelopes, paired with
    // two slow sweeping flares so distinct glowing spots drift across the pure theme base.
    let rising = |phase: f32, speed: f32| -> (f32, f32) {
        let u = (phase + t * speed).rem_euclid(1.0);
        let cy = 1.24 - u * 1.48;
        let env = (u * PI).sin().powi(2);
        (cy, env)
    };

    let (cy0, env0) = rising(0.22, 0.045);
    let (cy1, env1) = rising(0.72, 0.039);

    let make = |cx: f32, cy: f32, rx: f32, ry: f32, weight: f32| FlareBlob {
        cx,
        cy,
        inv_2rx2: 0.5 / (rx * rx),
        inv_2ry2: 0.5 / (ry * ry),
        weight,
        color: primary,
        core_color: luminous,
    };

    [
        // 0. Left-flank rising luminous flare
        make(
            0.13 + 0.11 * (t * 0.21 + 0.4).sin(),
            cy0,
            0.14,
            0.19,
            env0 * (0.85 + 0.15 * (t * 0.35).sin()),
        ),
        // 1. Right-flank rising flare (staggered phase)
        make(
            0.87 + 0.11 * (t * 0.18 + 1.9).cos(),
            cy1,
            0.14,
            0.20,
            env1 * (0.85 + 0.15 * (t * 0.31 + 1.6).sin()),
        ),
        // 2. Upper sweeping flare gliding horizontally across top/edges
        make(
            0.50 + 0.38 * (t * 0.15 + 2.3).sin(),
            0.15 + 0.12 * (t * 0.13 + 0.7).cos(),
            0.16,
            0.16,
            0.76 + 0.22 * (t * 0.29 + 0.5).sin(),
        ),
        // 3. Lower counter-sweeping flare gliding across bottom/flanks
        make(
            0.48 + 0.38 * (t * 0.14 + 4.1).cos(),
            0.86 + 0.10 * (t * 0.16 + 1.8).sin(),
            0.16,
            0.17,
            0.74 + 0.22 * (t * 0.26 + 2.2).cos(),
        ),
    ]
}

#[inline]
fn sample_field(
    u: f32,
    v: f32,
    base: [f32; 3],
    flares: &[FlareBlob; 4],
    dark_mode: bool,
    peak_mix: f32,
) -> Color32 {
    let mut sum_w = 0.0_f32;
    let mut acc = [0.0_f32; 3];

    for f in flares {
        let dx = u - f.cx;
        let dy = v - f.cy;
        let g = (-(dx * dx * f.inv_2rx2 + dy * dy * f.inv_2ry2)).exp();
        // Squared Gaussian tail keeps far-away regions 100% pure theme base (`pal.bg`),
        // while preserving wide, silky, edge-free blurry flares with brighter luminous cores.
        let halo = g * g * f.weight;
        if halo <= 1e-4 {
            continue;
        }
        let core_t = (g * g * g).clamp(0.0, 1.0) * 0.58;
        let flare_col = lerp_rgb(f.color, f.core_color, core_t);
        sum_w += halo;
        acc[0] += flare_col[0] * halo;
        acc[1] += flare_col[1] * halo;
        acc[2] += flare_col[2] * halo;
    }

    if sum_w <= 1e-4 {
        return from_rgb_f32(base);
    }

    let inv_w = 1.0 / sum_w;
    let mut flare_rgb = [acc[0] * inv_w, acc[1] * inv_w, acc[2] * inv_w];
    if !dark_mode {
        // Keep flares airy and vibrant against Light theme surfaces.
        flare_rgb = lerp_rgb(flare_rgb, [1.0, 1.0, 1.0], 0.12);
    }

    // Smooth soft-cap when two flares cross each other so overlaps glow without flooding.
    let mix = (1.0 - (-sum_w * 0.95).exp()) * peak_mix;
    let rgb = lerp_rgb(base, flare_rgb, mix);
    from_rgb_f32(rgb)
}

/// Derives the flare halo (`primary`) and brighter luminous center (`luminous`)
/// from the user's chosen animation color.
fn derive_flare_tones(tint: Color32) -> ([f32; 3], [f32; 3]) {
    let [r, g, b] = to_rgb_f32(tint);
    let (h, s, l) = rgb_to_hsl(r, g, b);

    let primary = hsl_to_rgb(h, s, l.clamp(0.28, 0.72));
    let luminous = hsl_to_rgb(
        (h - 14.0).rem_euclid(360.0),
        (s * 1.05).min(1.0),
        (l + (1.0 - l) * 0.36).clamp(0.48, 0.86),
    );
    (primary, luminous)
}

#[inline]
fn to_rgb_f32(c: Color32) -> [f32; 3] {
    [
        c.r() as f32 / 255.0,
        c.g() as f32 / 255.0,
        c.b() as f32 / 255.0,
    ]
}

#[inline]
fn from_rgb_f32(rgb: [f32; 3]) -> Color32 {
    Color32::from_rgb(
        (rgb[0].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[1].clamp(0.0, 1.0) * 255.0).round() as u8,
        (rgb[2].clamp(0.0, 1.0) * 255.0).round() as u8,
    )
}

#[inline]
fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn rgb_to_hsl(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let l = (max + min) * 0.5;
    let d = max - min;
    if d <= 1e-5 {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        d / (2.0 - max - min).max(1e-5)
    } else {
        d / (max + min).max(1e-5)
    };
    let mut h = if (max - r).abs() <= 1e-5 {
        (g - b) / d + if g < b { 6.0 } else { 0.0 }
    } else if (max - g).abs() <= 1e-5 {
        (b - r) / d + 2.0
    } else {
        (r - g) / d + 4.0
    };
    h *= 60.0;
    (h.rem_euclid(360.0), s.clamp(0.0, 1.0), l.clamp(0.0, 1.0))
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> [f32; 3] {
    if s <= 1e-5 {
        return [l, l, l];
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hk = h / 360.0;
    let hue = |mut t: f32| {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    [hue(hk + 1.0 / 3.0), hue(hk), hue(hk - 1.0 / 3.0)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_roundtrip_preserves_rgb() {
        for &[r, g, b] in &[
            [14u8, 132, 245],
            [244, 63, 94],
            [16, 185, 129],
            [139, 92, 246],
            [245, 158, 11],
        ] {
            let (h, s, l) = rgb_to_hsl(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0);
            let out = from_rgb_f32(hsl_to_rgb(h, s, l));
            assert!((out.r() as i16 - r as i16).abs() <= 2);
            assert!((out.g() as i16 - g as i16).abs() <= 2);
            assert!((out.b() as i16 - b as i16).abs() <= 2);
        }
    }

    #[test]
    fn dark_and_light_bases_preserve_expected_polarity() {
        let tint = Color32::from_rgb(167, 139, 250);
        let (primary, luminous) = derive_flare_tones(tint);
        let flares = evaluate_flares(4.2, primary, luminous);

        // Areas away from flares must remain very close to pure Dark/Light theme base,
        // while flare centers glow visibly above the base.
        let dark_base = Color32::from_rgb(7, 9, 12);
        let light_base = Color32::from_rgb(239, 243, 248);
        let luma = |c: Color32| 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;

        let mut dark_samples = Vec::new();
        let mut light_samples = Vec::new();
        for r in 0..=10 {
            for c in 0..=10 {
                let u = c as f32 / 10.0;
                let v = r as f32 / 10.0;
                dark_samples.push(luma(sample_field(u, v, to_rgb_f32(dark_base), &flares, true, 0.56)));
                light_samples.push(luma(sample_field(u, v, to_rgb_f32(light_base), &flares, false, 0.46)));
            }
        }
        dark_samples.sort_by(|a, b| a.total_cmp(b));
        light_samples.sort_by(|a, b| a.total_cmp(b));
        let dark_median = dark_samples[dark_samples.len() / 2];
        let light_median = light_samples[light_samples.len() / 2];
        let dark_peak = luma(sample_field(
            flares[2].cx,
            flares[2].cy,
            to_rgb_f32(dark_base),
            &flares,
            true,
            0.56,
        ));

        assert!(dark_samples[0] < 13.0, "open dark areas stay pure dark base: {}", dark_samples[0]);
        assert!(dark_median < 24.0, "majority of dark canvas stays true dark base: {dark_median}");
        assert!(dark_peak > dark_median + 35.0, "flare centers clearly glow: {dark_peak} vs {dark_median}");
        assert!(light_median > 225.0, "majority of light canvas stays true light base: {light_median}");
    }
}
