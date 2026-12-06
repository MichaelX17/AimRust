//! Procedural cloudless gradient sky dome mesh shared by outdoor arenas.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

/// Procedural hemisphere / dome mesh with inward-facing triangles and smooth vertex color
/// gradient from `horizon_color` at phi = 0 to `mid_color` to `zenith_color` overhead (phi = pi/2).
pub fn build_sky_gradient_mesh(
    radius: f32,
    segments_u: u32,
    segments_v: u32,
    horizon_color: [f32; 4],
    mid_color: [f32; 4],
    zenith_color: [f32; 4],
) -> Mesh {
    let vert_count = ((segments_v + 1) * (segments_u + 1)) as usize;
    let idx_count = (segments_v * segments_u * 6) as usize;
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    let mut positions = Vec::with_capacity(vert_count);
    let mut colors = Vec::with_capacity(vert_count);
    let mut indices = Vec::with_capacity(idx_count);

    let u_step = std::f32::consts::TAU / segments_u as f32;
    let min_phi = -0.05f32;
    let max_phi = std::f32::consts::FRAC_PI_2;
    let phi_range = max_phi - min_phi;

    for v_idx in 0..=segments_v {
        let t = v_idx as f32 / segments_v as f32;
        let phi = min_phi + t * phi_range;
        let (sin_phi, cos_phi) = phi.sin_cos();

        let t_norm = (phi / std::f32::consts::FRAC_PI_2).clamp(0.0, 1.0);
        let vertex_color = if t_norm < 0.35 {
            lerp_color(horizon_color, mid_color, t_norm / 0.35)
        } else {
            lerp_color(mid_color, zenith_color, (t_norm - 0.35) / 0.65)
        };

        for u_idx in 0..=segments_u {
            let theta = u_idx as f32 * u_step;
            let (sin_theta, cos_theta) = theta.sin_cos();

            positions.push([
                radius * cos_phi * sin_theta,
                radius * sin_phi,
                radius * cos_phi * cos_theta,
            ]);
            colors.push(vertex_color);
        }
    }

    let ring_stride = segments_u + 1;
    for v_idx in 0..segments_v {
        for u_idx in 0..segments_u {
            let b0 = v_idx * ring_stride + u_idx;
            let b1 = b0 + 1;
            let t0 = b0 + ring_stride;
            let t1 = t0 + 1;

            // Inward-facing CCW winding (eliminates double-sided cull_mode: None).
            indices.extend_from_slice(&[b0, t0, b1, b1, t0, t1]);
        }
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn lerp_color(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
        a[3] + (b[3] - a[3]) * t,
    ]
}
