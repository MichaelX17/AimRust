use bevy::prelude::*;

use crate::core::hit::{Miss, TargetHit};
use crate::core::hit_zone::HitZone;
use crate::core::score::RoundScore;
use crate::props::targets::{TargetGlowShell, TargetMaterial, TargetStrokeShell};

use super::types::*;

pub fn handle_shots(
    mut hits: MessageReader<TargetHit>,
    mut misses: MessageReader<Miss>,
    state: Res<PeekExerciseState>,
    mut score: ResMut<RoundScore>,
    mut targets: Query<(&mut PeekTarget, &mut PeekVisualState)>,
) {
    for hit in hits.read() {
        if hit.hit_zone == Some(HitZone::Head)
            && let Some(entity) = state.active_target
            && let Ok((mut target, mut visual)) = targets.get_mut(entity)
            && !matches!(target.phase, PeekPhase::Feedback { .. } | PeekPhase::Done)
        {
            score.points += 10;
            score.hits += 1;
            target.phase = PeekPhase::Feedback {
                timer: Timer::from_seconds(0.3, TimerMode::Once),
                is_headshot: true,
            };
            *visual = PeekVisualState::Headshot;
        } else if hit.hit_zone == Some(HitZone::Body)
            && let Some(entity) = state.active_target
            && let Ok((target, _)) = targets.get(entity)
            && !matches!(target.phase, PeekPhase::Feedback { .. } | PeekPhase::Done)
        {
            score.points -= 2;
        }
    }

    for _ in misses.read() {
        score.points -= 2;
        score.misses += 1;
    }
}

/// Updates only the direct children of targets whose `PeekVisualState` actually transitioned.
pub fn sync_target_mesh_material(
    target_material: Res<TargetMaterial>,
    peek_materials: Option<Res<PeekMaterials>>,
    targets: Query<(&PeekVisualState, &Children), Changed<PeekVisualState>>,
    mut meshes: Query<
        &mut MeshMaterial3d<StandardMaterial>,
        (Without<TargetGlowShell>, Without<TargetStrokeShell>),
    >,
) {
    let Some(peek_materials) = peek_materials else {
        return;
    };
    for (visual, children) in &targets {
        let desired = match visual {
            PeekVisualState::Headshot => &peek_materials.headshot,
            PeekVisualState::Despawn => &peek_materials.despawn,
            PeekVisualState::Normal => &target_material.0,
        };
        for child in children.iter() {
            if let Ok(mut mat_handle) = meshes.get_mut(child)
                && mat_handle.0 != *desired
            {
                *mat_handle = MeshMaterial3d(desired.clone());
            }
        }
    }
}
