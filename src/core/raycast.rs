//! Analytic raycasting primitives (`ray_sphere`, `ray_aabb`) and live `Transform` world lookup.

use bevy::prelude::*;

use crate::core::hit::TargetShape;

/// Analytic ray/sphere intersection; returns the distance along `dir`.
pub fn ray_sphere(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    if !origin.is_finite()
        || !dir.is_finite()
        || !center.is_finite()
        || !radius.is_finite()
        || radius <= 0.0
    {
        return None;
    }
    let oc = center - origin;
    let tca = oc.dot(dir);
    if tca < 0.0 {
        return None;
    }
    let d2 = oc.length_squared() - tca * tca;
    let r2 = radius * radius;
    if d2 > r2 {
        return None;
    }
    let t = tca - (r2 - d2).max(0.0).sqrt();
    (t.is_finite() && t >= 0.0).then_some(t)
}

/// Analytic ray/AABB intersection (slab method); returns the entry distance.
pub fn ray_aabb(origin: Vec3, dir: Vec3, center: Vec3, half_extents: Vec3) -> Option<f32> {
    if !origin.is_finite()
        || !dir.is_finite()
        || !center.is_finite()
        || !half_extents.is_finite()
    {
        return None;
    }
    let mut t_min = 0.0f32;
    let mut t_max = f32::INFINITY;
    let min = center - half_extents;
    let max = center + half_extents;

    for axis in 0..3 {
        let d = dir[axis];
        let o = origin[axis];
        if d.abs() < 1e-6 {
            if o < min[axis] || o > max[axis] {
                return None;
            }
            continue;
        }
        let mut t1 = (min[axis] - o) / d;
        let mut t2 = (max[axis] - o) / d;
        if t1 > t2 {
            std::mem::swap(&mut t1, &mut t2);
        }
        t_min = t_min.max(t1);
        t_max = t_max.min(t2);
        if t_min > t_max {
            return None;
        }
    }
    (t_min.is_finite() && t_max >= 0.0).then_some(t_min)
}

pub fn ray_hit(origin: Vec3, dir: Vec3, center: Vec3, shape: &TargetShape) -> Option<f32> {
    match *shape {
        TargetShape::Sphere { radius } => ray_sphere(origin, dir, center, radius),
        TargetShape::Box { half_extents } => ray_aabb(origin, dir, center, half_extents),
    }
}

/// Computes the live world-space translation of `entity` directly from `Transform`
/// hierarchy so `Update` hitscan never lags 1 frame behind `PostUpdate` propagation.
pub fn live_world_translation(
    entity: Entity,
    local: &Transform,
    parents: &Query<&ChildOf>,
    transforms: &Query<&Transform>,
) -> Vec3 {
    let mut pos = local.translation;
    let mut current = entity;
    for _ in 0..8 {
        let Ok(child_of) = parents.get(current) else {
            break;
        };
        let parent = child_of.parent();
        let Ok(parent_transform) = transforms.get(parent) else {
            break;
        };
        pos = parent_transform.transform_point(pos);
        current = parent;
    }
    pos
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_sphere_hits_and_rejects_nan_or_negative_radius() {
        let hit = ray_sphere(Vec3::ZERO, -Vec3::Z, Vec3::new(0.0, 0.0, -10.0), 1.0);
        assert!((hit.unwrap() - 9.0).abs() < 1e-4);

        // Behind camera
        assert!(ray_sphere(Vec3::ZERO, -Vec3::Z, Vec3::new(0.0, 0.0, 10.0), 1.0).is_none());
        // Non-finite or degenerate inputs
        assert!(ray_sphere(Vec3::NAN, -Vec3::Z, Vec3::new(0.0, 0.0, -10.0), 1.0).is_none());
        assert!(ray_sphere(Vec3::ZERO, Vec3::NAN, Vec3::new(0.0, 0.0, -10.0), 1.0).is_none());
        assert!(ray_sphere(Vec3::ZERO, -Vec3::Z, Vec3::new(0.0, 0.0, -10.0), 0.0).is_none());
        assert!(ray_sphere(Vec3::ZERO, -Vec3::Z, Vec3::new(0.0, 0.0, -10.0), -1.0).is_none());
    }

    #[test]
    fn ray_aabb_hits_and_rejects_nan() {
        let hit = ray_aabb(
            Vec3::ZERO,
            -Vec3::Z,
            Vec3::new(0.0, 0.0, -10.0),
            Vec3::splat(1.0),
        );
        assert!((hit.unwrap() - 9.0).abs() < 1e-4);

        // Miss
        assert!(
            ray_aabb(
                Vec3::ZERO,
                -Vec3::Z,
                Vec3::new(5.0, 0.0, -10.0),
                Vec3::splat(1.0)
            )
            .is_none()
        );
        // NaN ray must never report a hit
        assert!(
            ray_aabb(
                Vec3::ZERO,
                Vec3::NAN,
                Vec3::new(0.0, 0.0, -10.0),
                Vec3::splat(1.0)
            )
            .is_none()
        );
        assert!(
            ray_aabb(
                Vec3::NAN,
                -Vec3::Z,
                Vec3::new(0.0, 0.0, -10.0),
                Vec3::splat(1.0)
            )
            .is_none()
        );
    }
}
