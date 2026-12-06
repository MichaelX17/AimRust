use bevy_egui::egui::{self, Align, Layout};

use crate::core::config::{MsaaMode, Settings, WindowMode};
use crate::core::ui::widgets;
use super::components::{self, ROW_HEIGHT};

pub fn video_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    components::toggle_row(ui, "VSync", &mut settings.video.vsync);
    components::slider_row_u32(ui, "FPS cap", &mut settings.video.fps_cap, 0..=360, None);

    let row_w = ui.available_width();
    ui.allocate_ui_with_layout(
        egui::vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("Window mode")
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("window_mode")
                    .selected_text(settings.video.window_mode.as_str())
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for mode in [
                            WindowMode::Windowed,
                            WindowMode::Borderless,
                            WindowMode::Fullscreen,
                        ] {
                            ui.selectable_value(
                                &mut settings.video.window_mode,
                                mode,
                                mode.as_str(),
                            );
                        }
                    });
            });
        },
    );

    ui.allocate_ui_with_layout(
        egui::vec2(row_w, ROW_HEIGHT),
        Layout::left_to_right(Align::Center),
        |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new("MSAA")
                        .size(13.0)
                        .color(widgets::text_weak()),
                )
                .truncate(),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                egui::ComboBox::from_id_salt("msaa_mode")
                    .selected_text(settings.video.msaa.as_str())
                    .width(120.0)
                    .show_ui(ui, |ui| {
                        for mode in [MsaaMode::Off, MsaaMode::Sample2, MsaaMode::Sample4] {
                            ui.selectable_value(&mut settings.video.msaa, mode, mode.as_str());
                        }
                    });
            });
        },
    );
}

pub fn gameplay_controls(ui: &mut egui::Ui, settings: &mut Settings) {
    components::toggle_row(ui, "Show gun", &mut settings.show_gun);
    components::toggle_row(ui, "Hold to ADS", &mut settings.hold_to_ads);
    components::toggle_row(ui, "Recoil", &mut settings.recoil_enabled);
    components::toggle_row(ui, "Camera shake", &mut settings.camera_shake_enabled);
}
