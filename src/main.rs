use bevy::app::TaskPoolThreadAssignmentPolicy;
use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{MemoryHints, RenderCreation, WgpuSettings};
use bevy::window::{WindowPlugin, WindowResolution};

mod core;
mod props;
mod tasks;
pub mod world;

fn main() {
    let initial_settings = core::config::load_or_default();
    let initial_pal = core::ui::theme_palette::update_from_appearance(&initial_settings.appearance);
    let initial_clear = Color::srgb_u8(initial_pal.bg.r(), initial_pal.bg.g(), initial_pal.bg.b());
    let initial_present_mode = core::video::bevy_present_mode(&initial_settings.video);
    let initial_window_mode = core::video::bevy_window_mode(&initial_settings.video);

    App::new()
        .insert_resource(ClearColor(initial_clear))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "AimRust".into(),
                        name: Some("io.github.michaelx17.AimRust".into()),
                        resolution: WindowResolution::new(1280, 720),
                        present_mode: initial_present_mode,
                        mode: initial_window_mode,
                        visible: false,
                        ..default()
                    }),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(
                        WgpuSettings {
                            memory_hints: MemoryHints::MemoryUsage,
                            ..default()
                        }
                        .into(),
                    ),
                    // Compile egui's render pipeline synchronously before the very first
                    // present() so Wayland/X11 never maps a blank black frame while shaders build.
                    synchronous_pipeline_compilation: true,
                    ..default()
                })
                .set(TaskPoolPlugin {
                    task_pool_options: TaskPoolOptions {
                        min_total_threads: 1,
                        max_total_threads: 4,
                        io: TaskPoolThreadAssignmentPolicy {
                            min_threads: 1,
                            max_threads: 1,
                            percent: 0.25,
                            on_thread_spawn: None,
                            on_thread_destroy: None,
                        },
                        async_compute: TaskPoolThreadAssignmentPolicy {
                            min_threads: 1,
                            max_threads: 1,
                            percent: 0.25,
                            on_thread_spawn: None,
                            on_thread_destroy: None,
                        },
                        compute: TaskPoolThreadAssignmentPolicy {
                            min_threads: 1,
                            max_threads: 2,
                            percent: 1.0,
                            on_thread_spawn: None,
                            on_thread_destroy: None,
                        },
                    },
                }),
        )
        .add_plugins((
            crate::core::CorePlugin,
            crate::props::PropsPlugin,
            crate::tasks::TasksPlugin,
        ))
        .insert_resource(initial_settings)
        .run();
}
