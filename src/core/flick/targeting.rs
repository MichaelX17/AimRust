//! Motion-aware active target selection for multi-target Click tasks (e.g. Sixshot, Gridshot).

use bevy::prelude::*;

use super::types::TrailPoint;

/// Candidate target snapshot: `(entity, world_pos, angular_dist_deg, err_deg, radius_deg)`.
pub type TargetCandidate = (Entity, Vec3, f32, Vec2, f32);

/// Computes recent camera angular motion `(yaw_deg, pitch_deg)` and speed `(deg/s)`
/// over a ~25–40ms trail window to detect deliberate flick intent without 1-frame jitter.
pub fn recent_aim_motion_deg(cam: &Transform, trail: &[TrailPoint]) -> (Vec2, f32) {
    let Some(sample) = trail
        .iter()
        .rev()
        .find(|pt| pt.age_s >= 0.024)
        .or_else(|| trail.first())
    else {
        return (Vec2::ZERO, 0.0);
    };
    let dt = sample.age_s.max(0.008);
    let local_prev = cam.rotation.inverse() * sample.world_dir.normalize_or_zero();
    let fwd = (-local_prev.z).max(0.001);
    let delta = Vec2::new(
        -local_prev.x.atan2(fwd).to_degrees(),
        -local_prev.y.atan2(fwd).to_degrees(),
    );
    if !delta.is_finite() {
        return (Vec2::ZERO, 0.0);
    }
    (delta, delta.length() / dt)
}

/// Selects the active target, keeping the current target sticky unless the player
/// aims directly at another target or flicks decisively along another target's vector.
pub fn select_active_target(
    aiming: Option<Entity>,
    current: Option<Entity>,
    (move_delta, move_speed): (Vec2, f32),
    candidates: &[TargetCandidate],
) -> Option<TargetCandidate> {
    if let Some(e) = aiming
        && let Some(&found) = candidates.iter().find(|c| c.0 == e)
    {
        return Some(found);
    }

    let cur = current.and_then(|e| candidates.iter().find(|c| c.0 == e).copied());
    if let Some(cur_c) = cur {
        if move_delta.length() >= 0.55 && move_speed >= 25.0 {
            let move_dir = move_delta.normalize();
            let cur_align = cur_c.3.normalize_or_zero().dot(move_dir);
            let better = candidates
                .iter()
                .filter(|c| c.0 != cur_c.0)
                .filter_map(|&c| {
                    let align = c.3.normalize_or_zero().dot(move_dir);
                    let strongly_aligned = align >= 0.82
                        && align > cur_align + 0.25
                        && (cur_align < 0.55 || c.2 < cur_c.2 * 0.85);
                    let much_closer = align >= 0.65 && c.2 < cur_c.2 * 0.55;
                    (strongly_aligned || much_closer).then_some((c, align / (c.2 + 2.0)))
                })
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(c, _)| c);
            if let Some(next_c) = better {
                return Some(next_c);
            }
        }
        return Some(cur_c);
    }

    candidates
        .iter()
        .min_by(|a, b| a.2.total_cmp(&b.2))
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cand(id: u32, err: Vec2) -> TargetCandidate {
        let e = Entity::from_raw_u32(id).expect("valid entity id");
        (e, Vec3::ZERO, err.length(), err, 1.0)
    }

    #[test]
    fn switches_to_target_aligned_with_decisive_flick() {
        let left = cand(1, Vec2::new(-8.0, 0.0));
        let right = cand(2, Vec2::new(10.0, 0.5));
        // Player starts moving decisively right toward `right`
        let picked = select_active_target(None, Some(left.0), (Vec2::new(1.5, 0.05), 60.0), &[left, right]);
        assert_eq!(picked.map(|c| c.0), Some(right.0));
    }

    #[test]
    fn stays_sticky_on_micro_jitter() {
        let left = cand(1, Vec2::new(-8.0, 0.0));
        let right = cand(2, Vec2::new(10.0, 0.0));
        // Tiny slow drift should NOT break stickiness
        let picked = select_active_target(None, Some(left.0), (Vec2::new(0.2, 0.0), 8.0), &[left, right]);
        assert_eq!(picked.map(|c| c.0), Some(left.0));
    }
}
