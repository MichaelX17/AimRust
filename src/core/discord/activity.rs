//! Builds Discord Rich Presence activity snapshots from Bevy game state.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::core::round::RoundTimer;
use crate::core::score::{RoundScore, click_accuracy, scoring_mode};
use crate::core::state::AppState;
use crate::core::task_api::{ScoringMode, SelectedTask, TaskRegistry};

use super::ipc::ActivityPayload;
use super::{LARGE_IMAGE_KEY, LARGE_IMAGE_TEXT};

pub(super) fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn task_display_name<'a>(registry: &'a TaskRegistry, selected: &'a SelectedTask) -> &'a str {
    registry
        .0
        .iter()
        .find(|t| t.id == selected.0)
        .map(|t| t.name)
        .filter(|name| !name.is_empty())
        .unwrap_or("Training")
}

pub(super) fn build_activity(
    app_state: AppState,
    selected: &SelectedTask,
    registry: &TaskRegistry,
    timer: &RoundTimer,
    score: &RoundScore,
    session_start: u64,
) -> ActivityPayload {
    let task_name = task_display_name(registry, selected);
    let now = unix_now_secs();

    let (details, state_text, start_timestamp, end_timestamp) = match app_state {
        AppState::Menu => (
            "In Main Menu".to_owned(),
            "Ready to train".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::Appearance => (
            "Customizing Appearance".to_owned(),
            "Styling interface".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::Settings => (
            "Configuring Settings".to_owned(),
            "Customizing loadout".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::TaskSelect => (
            "Browsing Tasks".to_owned(),
            "Choosing a scenario".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::TimeSelect => (
            format!("Preparing {task_name}"),
            "Selecting round duration".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::Countdown | AppState::Resuming => (
            format!("Starting {task_name}"),
            "Get ready...".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::Playing => {
            let remaining = timer.remaining.ceil().max(0.0) as u64;
            let end = (remaining > 0).then_some(now.saturating_add(remaining));
            let start = end.is_none().then_some(now);
            (format!("Playing {task_name}"), "In Round".to_owned(), start, end)
        }
        AppState::Paused => (
            format!("Paused — {task_name}"),
            "Taking a breather".to_owned(),
            None,
            None,
        ),
        AppState::Results => {
            let summary = if timer.doa_failed {
                "DOA Failed".to_owned()
            } else if scoring_mode(registry, selected) == ScoringMode::Click {
                let acc = click_accuracy(score);
                format!("Score: {} • {acc:.0}% acc", score.points.max(0))
            } else {
                format!("Score: {}", score.points.max(0))
            };
            (
                format!("Finished {task_name}"),
                summary,
                Some(session_start),
                None,
            )
        }
        AppState::SensFinderSetup => (
            "Adaptive Sensitivity Finder".to_owned(),
            "Configuring diagnostic".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::SensFinderPlaying => (
            "Adaptive Sensitivity Finder".to_owned(),
            "Running aiming gauntlet".to_owned(),
            Some(session_start),
            None,
        ),
        AppState::SensFinderPaused => (
            "Adaptive Sensitivity Finder".to_owned(),
            "Paused".to_owned(),
            None,
            None,
        ),
        AppState::SensFinderResults => (
            "Adaptive Sensitivity Finder".to_owned(),
            "Reviewing sensitivity report".to_owned(),
            Some(session_start),
            None,
        ),
    };

    ActivityPayload {
        details,
        state: state_text,
        start_timestamp,
        end_timestamp,
        large_image: LARGE_IMAGE_KEY,
        large_text: LARGE_IMAGE_TEXT,
    }
}
