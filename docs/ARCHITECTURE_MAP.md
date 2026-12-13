# AimRust — Architecture Map

> High-signal map of the codebase. Use this to jump straight to the right module instead of broad directory scans.

## Top-Level Layout
```text
src/
├── main.rs            # App bootstrap: WindowPlugin (Wayland/X11 app ID), CorePlugin, PropsPlugin, TasksPlugin
├── core/              # Engine core, state machine, TOML persistence, audio, input, Discord IPC, egui UI
│   ├── discord/       # Zero-dep Discord Rich Presence IPC client
│   └── ui/            # ALL UI (strictly egui; zero bevy_ui anywhere in repo)
├── props/             # 3D entity builders: targets.rs, gun.rs, environment.rs
├── tasks/             # 14 self-contained aim task modules + _template + mod.rs (register_tasks!)
└── world/             # 3D arena builders (default, cylinder, graybox, open_horizon, superflicks, tenz_corridor, ...)
```

## Core Subsystems (`src/core/`)
- **State & Lifecycle:** `state.rs` (`AppState`, `TaskState`), `round.rs` (countdown/timer), `score.rs` (hit/miss tracking).
- **Task Contract:** `task_api.rs` (`TaskRegistry`, `TaskInfo`, `SelectedTask`, `task_playing`), `hit.rs`, `hit_zone.rs` (raycasting & `HitMessage` / `MissMessage` — Bevy 0.20 messages, not events).
- **Camera & Controls:** `camera.rs`, `input.rs`, `ads.rs`, `settings.rs` (runtime `HeadhunterAdsState` only — **not** persistence), `video.rs`, `crosshair.rs`.
- **Audio:** `audio.rs` (307 LOC), `audio_worker.rs` (374 LOC) — PCM16 hit/miss synthesis & playback.
- **Arena & HUD Wrappers:** `arena.rs`, `hud.rs`.

## Persistence & Config Layer (Local TOML — No SQL DB)
- **`src/core/paths.rs`**: `OnceLock`-cached config directory resolution. Portable mode activates if `portable.ini`, `portable.txt` (case-insensitive), or `AimRust.config/` exists beside `$APPIMAGE`, `$OWD`, CWD, or the executable; otherwise falls back to `dirs::config_dir()/AimRust/`.
- **`src/core/config.rs`**: `settings.toml` (`Settings`: `CrosshairCfg`, `ColorsCfg`, `AppearanceCfg`, `VideoCfg`, `AudioCfg`, `TargetCfg`, `GunCfg`, gameplay flags). Debounced 0.5s autosave; atomic write via `.toml.tmp` + rename.
- **`src/core/storage.rs`**: `scores.toml` (`Scores { tasks: BTreeMap<String, TaskScores> }`: `recent` capped at 28, `best` keyed by duration string; skips DOA failures).
- **Schema Evolution:** No explicit version number. Backward/forward compatibility relies on `#[serde(default)]` on all persisted structs. Corrupt TOML files are backed up to `*.toml.bak` and reset to defaults.

## UI Architecture (`src/core/ui/`)
- **Strict Boundary:** All UI is `bevy_egui = "=0.43.1"`. Never use `bevy_ui`, `Node`, or `Text2d`, and never import `egui` inside `src/tasks/` or `src/world/`.
- **Dynamic Design Tokens (v0.1.2+):**
  - `theme_palette.rs` — `UiPalette` derived from `AppearanceCfg` (dark/light, custom canvas/surface, radii, borders, specular rims, `BackgroundStyle`), cached via `theme_palette::current()`.
  - `theme.rs` — egui style application and shared chrome helpers.
  - `widgets.rs` — accessor functions (`widgets::surface()`, `widgets::text()`, `widgets::border()`, etc.) and reusable widgets (`page`, `page_inner`, `fixed_card`, `primary_button`, `ghost_button`, etc.).
- **Screens & Submodules:** `menu/` (14 files), `settings/` (15 files, incl. `panorama.rs`, `gun.rs`, `sections.rs`), `appearance/` (4 files), `results/` (7 files), `task_select/` (2 files), plus `hud.rs`, `pause.rs`, `exit_modal.rs`, `palette.rs` (command palette), `animated_bg.rs`, `time_select.rs`.
- **Shader Fix:** `src/core/ui/mod.rs` replaces `EGUI_SHADER_HANDLE` with `egui_premul_linear.wesl` to fix premultiplied sRGB→linear edge darkening on light surfaces.

## Tasks (`src/tasks/`)
- Registered in one place via `register_tasks!(...)` in `src/tasks/mod.rs`.
- Each task lives in `src/tasks/<name>/mod.rs` (with optional helper submodules) exporting `INFO: TaskInfo` and `pub fn plugin() -> impl Plugin`.
- Strict isolation: no cross-task imports; tasks read `Settings` read-only and never draw egui directly. Full guide: `docs/ADDING_A_TASK.md`.

## Packaging & Release
- **Linux AppImage:** `packaging/build-appimage.sh` reads version from `Cargo.toml`, builds `--release`, stages binary + selective runtime assets (`assets/models/pistol.glb`, `assets/audio/`, `assets/LICENSES.md`), installs desktop/metainfo/hub files, and outputs `dist/AimRust-<ver>-<arch>.AppImage` + `.sha256`.
- **Windows:** `build_windows.sh` runs `cargo xwin build --target x86_64-pc-windows-msvc --release`; `assets/` must ship alongside `AimRust.exe`. See `CROSS_COMPILE.md`.
