use bevy_egui::egui;

use crate::core::config::Settings;
use super::components;

pub fn aim_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    components::slider_row(
        ui,
        "Sensitivity",
        &mut settings.sens,
        0.1..=10.0,
        1,
        None,
    );
    components::slider_row(
        ui,
        "FOV (Horizontal)",
        &mut settings.fov_h,
        60.0..=130.0,
        1,
        None,
    );
}
