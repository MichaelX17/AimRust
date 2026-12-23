//! Real-time gameplay Flick Assist overlay (`EguiPrimaryContextPass`, behind Crosshair).

pub mod draw;

use bevy::prelude::*;
use bevy::window::{PrimaryWindow, Window};
use bevy_egui::egui::{Id, LayerId, Order, Pos2, Vec2, pos2, vec2};
use bevy_egui::EguiContexts;

use crate::core::camera::PlayerCamera;
use crate::core::config::Settings;
use crate::core::flick::{FlickPhase, LiveFlickState};
use crate::core::hit::AimingAt;
use crate::core::score::scoring_mode;
use crate::core::task_api::{ScoringMode, SelectedTask, TaskRegistry};
use crate::core::ui::theme_palette;

use draw::{FlickOverlayFrame, ProjectedCue, ProjectedTrailPt};

const TRAIL_LIFETIME_S: f32 = 0.35;

/// Projects live 3D flick telemetry into 2D viewport space and paints enabled cues.
#[allow(clippy::too_many_arguments)]
pub fn flick_assist_ui(
    mut contexts: EguiContexts,
    time: Res<Time>,
    settings: Res<Settings>,
    registry: Res<TaskRegistry>,
    selected: Res<SelectedTask>,
    aiming: Res<AimingAt>,
    live: Res<LiveFlickState>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform, &Transform), With<PlayerCamera>>,
) {
    if !settings.flick_assist.enabled {
        return;
    }
    if scoring_mode(&registry, &selected) != ScoringMode::Click {
        return;
    }
    let Ok(ctx) = contexts.ctx_mut() else {
        return;
    };
    let Ok(window) = windows.single() else {
        return;
    };
    let Ok((camera, cam_gt, cam_tf)) = cameras.single() else {
        return;
    };

    let scale = window.scale_factor() / ctx.pixels_per_point().max(0.1);
    let project = |world: Vec3| -> Option<Pos2> {
        let vp = camera.world_to_viewport(cam_gt, world).ok()?;
        if !vp.is_finite() {
            return None;
        }
        Some(pos2(vp.x * scale, vp.y * scale))
    };

    let crosshair = ctx.content_rect().center();
    let cam_pos = cam_tf.translation;
    let cam_right = *cam_tf.right();

    let (target_pos, target_radius_px, origin_pos, proj_dist, phase, speed_deg_s, perp_deg, on_target, hesitation_frac) =
        if let Some(active) = live.active.as_ref() {
            let dist = cam_pos.distance(active.target_pos).max(1.0);
            let t_pos = project(active.target_pos);
            let world_r = active.target_radius_deg.to_radians().tan() * dist;
            let edge_pos = project(active.target_pos + cam_right * world_r);
            let radius_px = match (t_pos, edge_pos) {
                (Some(c), Some(e)) => c.distance(e).clamp(8.0, 96.0),
                _ => 18.0,
            };
            let o_pos = project(cam_pos + active.origin_dir.normalize_or_zero() * dist);
            let on_tgt = aiming.0 == Some(active.target);
            let hes_thresh_s = (settings.flick_assist.hesitation_threshold_ms * 0.001).max(0.05);
            let hes_frac = if on_tgt {
                active.on_target_dwell_s / hes_thresh_s
            } else {
                0.0
            };
            (
                t_pos,
                radius_px,
                o_pos,
                dist,
                active.phase,
                active.current_speed_deg_s,
                active.current_perp_deg,
                on_tgt,
                hes_frac,
            )
        } else {
            (None, 18.0, None, 10.0, FlickPhase::Idle, 0.0, 0.0, false, 0.0)
        };

    let next_target_pos = live.next_target.and_then(|(_, pos)| project(pos));

    let trail: Vec<ProjectedTrailPt> = live
        .trail
        .iter()
        .filter_map(|pt| {
            let pos = project(cam_pos + pt.world_dir.normalize_or_zero() * proj_dist)?;
            Some(ProjectedTrailPt {
                pos,
                age_frac: (pt.age_s / TRAIL_LIFETIME_S).clamp(0.0, 1.0),
                perp_deg: pt.perp_deg,
            })
        })
        .collect();

    let cues: Vec<ProjectedCue> = live
        .cues
        .iter()
        .filter_map(|cue| {
            let pos = project(cue.world_pos)?;
            // Screen Y is inverted relative to pitch-up
            let dir = vec2(cue.approach_dir_deg.x, -cue.approach_dir_deg.y);
            let dir = if dir.length_sq() > 1e-4 {
                dir.normalized()
            } else {
                Vec2::X
            };
            Some(ProjectedCue {
                pos,
                age_frac: (cue.age_s / cue.lifetime_s.max(0.05)).clamp(0.0, 1.0),
                outcome: cue.outcome,
                dir,
                hit: cue.hit,
            })
        })
        .collect();

    let frame = FlickOverlayFrame {
        crosshair,
        target_pos,
        target_radius_px,
        origin_pos,
        next_target_pos,
        trail,
        phase,
        speed_deg_s,
        perp_deg,
        on_target,
        hesitation_frac,
        time_s: time.elapsed_secs(),
        cues,
    };

    let pal = theme_palette::current();
    let painter = ctx.layer_painter(LayerId::new(Order::Middle, Id::new("flick_assist_overlay")));
    draw::paint_flick_assist(&painter, &frame, &settings.flick_assist, &pal);
}
