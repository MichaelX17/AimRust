use bevy::prelude::*;
use bevy_egui::EguiStartupSet;

pub mod ads;
pub mod ads_sight;
pub mod arena;
pub mod audio;
mod audio_worker;
pub mod camera;
pub mod config;
pub mod discord;
pub mod flick;
pub mod hit;
pub mod hit_zone;
pub mod input;
pub mod paths;
pub mod raycast;
pub mod round;
pub mod score;
pub mod sens_finder;
pub mod settings;
pub mod state;
pub mod storage;
pub mod task_api;
pub mod ui;
pub mod updater;
pub mod video;
pub mod win_icon;

pub struct CorePlugin;

impl Plugin for CorePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<state::AppState>()
            .insert_resource(video::initial_winit_settings())
            .init_resource::<task_api::TaskRegistry>()
            .init_resource::<task_api::SelectedTask>()
            .init_resource::<config::Settings>()
            .init_resource::<settings::HeadhunterAdsState>()
            .add_plugins((
                ui::UiPlugin,
                ads::AdsPlugin,
                arena::ArenaPlugin,
                audio::AudioPlugin,
                round::RoundPlugin,
                input::InputPlugin,
                hit::HitPlugin,
                flick::FlickPlugin,
                score::ScorePlugin,
                sens_finder::SensFinderPlugin,
                storage::StoragePlugin,
                discord::DiscordPresencePlugin,
                updater::UpdaterPlugin,
            ))
            .add_systems(
                PreStartup,
                camera::spawn_player_camera.before(EguiStartupSet::InitContexts),
            )
            .add_systems(
                Update,
                (
                    config::autosave_settings,
                    video::apply_video_settings,
                    camera::sync_camera_recoil
                        .in_set(hit::GameplaySet::CameraSync)
                        .run_if(in_state(state::AppState::Playing)),
                    camera::trigger_recoil
                        .in_set(hit::GameplaySet::Feedback)
                        .run_if(in_state(state::AppState::Playing)),
                ),
            )
            .add_systems(
                PostUpdate,
                (video::reveal_primary_window, video::sync_winit_power_mode),
            )
            .add_systems(Last, video::limit_fps);
    }
}
