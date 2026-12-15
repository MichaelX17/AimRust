//! Procedural inward-facing cylinder wall mesh builder used by SuperFlicks chambers & shafts.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::mesh::{Indices, PrimitiveTopology};

/// Procedural inward-facing cylinder wall mesh with correct interior winding,
/// inward normals, and clean tiled UVs.
pub fn build_inward_cylinder_mesh(radius: f32, height: f32, segments: u32) -> Mesh {
    let vert_count = ((segments + 1) * 2) as usize;
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD);
    let mut positions = Vec::with_capacity(vert_count);
    let mut normals = Vec::with_capacity(vert_count);
    let mut uvs = Vec::with_capacity(vert_count);
    let mut indices = Vec::with_capacity((segments * 6) as usize);

    let seg_f = segments as f32;
    let circumference = radius * std::f32::consts::TAU;

    for y_idx in 0..=1 {
        let y = y_idx as f32 * height;
        let v = y_idx as f32 * (height / 10.0);
        for s in 0..=segments {
            let u = s as f32 / seg_f;
            let theta = u * std::f32::consts::TAU;
            let (sin_t, cos_t) = theta.sin_cos();

            positions.push([radius * cos_t, y, radius * sin_t]);
            normals.push([-cos_t, 0.0, -sin_t]);
            uvs.push([u * (circumference / 10.0), v]);
        }
    }

    let ring_stride = segments + 1;
    for s in 0..segments {
        let b0 = s;
        let b1 = s + 1;
        let t0 = b0 + ring_stride;
        let t1 = b1 + ring_stride;
        indices.extend_from_slice(&[b0, b1, t0, b1, t1, t0]);
    }

    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
