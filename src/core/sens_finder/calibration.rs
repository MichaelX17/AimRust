//! Physical mousepad swipe DPI calibration using raw Bevy `MouseMotion` counts.

use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;

use crate::core::sens_finder::game_profiles::CM_PER_INCH;

/// Runtime state for physical mousepad DPI calibration on the Setup screen.
#[derive(Resource, Clone, Debug)]
pub struct DpiCalibrationState {
    /// Whether raw mouse counts are actively being captured (locks cursor while true).
    pub capturing: bool,
    /// Known physical swipe distance in centimeters (e.g. 10, 15, 20, 30 cm).
    pub target_distance_cm: f32,
    /// Accumulated horizontal + vertical raw counts during the active swipe.
    pub accumulated_delta: Vec2,
    /// Number of raw motion events received in the current capture.
    pub sample_events: u32,
    /// Most recently computed effective DPI (if valid).
    pub measured_dpi: Option<f32>,
    /// Optional status/error message for the UI.
    pub status_msg: String,
}

impl Default for DpiCalibrationState {
    fn default() -> Self {
        Self {
            capturing: false,
            target_distance_cm: 20.0,
            accumulated_delta: Vec2::ZERO,
            sample_events: 0,
            measured_dpi: None,
            status_msg: String::new(),
        }
    }
}

impl DpiCalibrationState {
    pub fn start_capture(&mut self) {
        self.capturing = true;
        self.accumulated_delta = Vec2::ZERO;
        self.sample_events = 0;
        self.status_msg = "Swipe straight across your chosen distance, then click or press Space/Esc to stop.".into();
    }

    pub fn finish_capture(&mut self) {
        self.capturing = false;
        let counts = self.accumulated_delta.length();
        let dist_cm = self.target_distance_cm.clamp(2.0, 100.0);
        if counts < 40.0 {
            self.measured_dpi = None;
            self.status_msg = "Movement too short (<40 counts). Try swiping further and retry.".into();
            return;
        }
        let dpi = (counts / dist_cm) * CM_PER_INCH;
        if !(100.0..=16000.0).contains(&dpi) {
            self.measured_dpi = None;
            self.status_msg = format!(
                "Measured {dpi:.0} DPI is outside normal bounds (100–16000). Check distance & retry."
            );
            return;
        }
        let rounded = (dpi / 10.0).round() * 10.0;
        self.measured_dpi = Some(rounded);
        self.status_msg = format!(
            "Measured ~{rounded:.0} DPI ({counts:.0} counts over {dist_cm:.0} cm)."
        );
    }

    pub fn cancel(&mut self) {
        self.capturing = false;
        self.accumulated_delta = Vec2::ZERO;
        self.sample_events = 0;
        self.status_msg.clear();
    }
}

/// Captures raw `MouseMotion` deltas while physical DPI calibration is active.
pub fn capture_calibration_motion(
    mut calib: ResMut<DpiCalibrationState>,
    keys: Res<ButtonInput<KeyCode>>,
    buttons: Res<ButtonInput<MouseButton>>,
    mut motion: MessageReader<MouseMotion>,
) {
    if !calib.capturing {
        return;
    }
    for ev in motion.read() {
        calib.accumulated_delta += ev.delta;
        calib.sample_events = calib.sample_events.saturating_add(1);
    }
    if keys.just_pressed(KeyCode::Escape)
        || keys.just_pressed(KeyCode::Space)
        || keys.just_pressed(KeyCode::Enter)
        || buttons.just_pressed(MouseButton::Left)
        || buttons.just_pressed(MouseButton::Right)
    {
        calib.finish_capture();
    }
}
