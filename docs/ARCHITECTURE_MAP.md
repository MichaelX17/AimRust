# AimRust — Architecture Map

> High-signal map of the codebase. Use this to jump straight to the right module instead of broad directory scans. `scripts/dev/sync-check.mjs` checks `src/` against this map for unmapped files.

## Top-Level Layout
```text
src/
├── main.rs            # App bootstrap: WindowPlugin (Wayland/X11 app ID), CorePlugin, PropsPlugin, TasksPlugin
├── core/              # Engine core, state machine, TOML persistence, audio, input, sens_finder, Discord IPC, egui UI
├── props/             # 3D entity builders (targets, target_glow, gun, environment, particles)
├── tasks/             # 14 self-contained aim task modules + _template + mod.rs (register_tasks!)
└── world/             # 3D arena builders (default, night, cylinder, open_horizon, tenz_corridor, superflicks)
```

## Core Subsystems (`src/core/`)
- **Entry & Lifecycle:** `src/main.rs`, `src/core/mod.rs`, `src/core/state.rs` (`AppState`, `TaskState`), `src/core/round.rs` (countdown/timer), `src/core/score.rs` (hit/miss tracking).
- **Task Contract & Raycasting:** `src/core/task_api.rs` (`TaskRegistry`, `TaskInfo`, `SelectedTask`, `task_playing`), `src/core/hit.rs`, `src/core/hit_zone.rs`, `src/core/raycast.rs` (`TargetHit`, `Miss`, `TargetExpired` — Bevy 0.20 messages, not events).
- **Camera, Controls & Arena:** `src/core/camera.rs`, `src/core/input.rs`, `src/core/ads.rs`, `src/core/ads_sight.rs`, `src/core/settings.rs` (runtime `HeadhunterAdsState` only — not persistence), `src/core/video.rs`, `src/core/win_icon.rs`, `src/core/arena.rs`.
- **Audio:** `src/core/audio.rs`, `src/core/audio_worker.rs` — PCM16 hit/miss synthesis & background worker playback.
- **Adaptive Sensitivity Finder:** `src/core/sens_finder/` — drills, metrics, aggregation, scoring, optimizer, game profiles, calibration, insights, history, and types.
- **Flick Telemetry & Kinematics:** `src/core/flick/` — headless Flick Assist configuration (`config.rs`), live/session types (`types.rs`), pure angular kinematics & classification (`math.rs`), and Click-mode recorder (`recorder.rs`, `FlickPlugin`).
- **Discord IPC:** `src/core/discord/` — zero-dependency Discord Rich Presence IPC client (`DiscordIpcPlugin`).
- **Self-Updater:** `src/core/updater/` — zero-dependency cross-platform (Windows `.zip`/`.exe` + Linux `.AppImage`) GitHub Releases self-updater (`UpdaterPlugin`: `version`, `sha256`, `json`, `github`, `stage`, `windows`, `linux`).

## Persistence & Config Layer (Local TOML — No SQL DB)
- **`src/core/paths.rs`**: `OnceLock`-cached config directory resolution. Portable mode activates if `portable.ini`, `portable.txt` (case-insensitive), or `AimRust.config/` exists beside `$APPIMAGE`, `$OWD`, CWD, or the executable; otherwise falls back to `dirs::config_dir()/AimRust/`.
- **`src/core/config.rs`**: `settings.toml` (`Settings`: `CrosshairCfg`, `ColorsCfg`, `AppearanceCfg`, `VideoCfg`, `AudioCfg`, `TargetCfg`, `GunCfg`, gameplay flags). Debounced 0.5s autosave; atomic write via `.toml.tmp` + rename.
- **`src/core/storage.rs`**: `scores.toml` (`Scores { tasks: BTreeMap<String, TaskScores> }`: `recent` capped at 28, `best` keyed by duration string; skips DOA failures).
- **Schema Evolution:** Backward/forward compatibility relies on `#[serde(default)]` on persisted structs. Corrupt TOML files are backed up to `*.toml.bak` and reset to defaults.

## UI Architecture (Strictly `bevy_egui`)
- **Strict Boundary:** All UI is `bevy_egui = "=0.43.1"`. Never use `bevy_ui`, `Node`, or `Text2d`, and never import `egui` inside `src/tasks/` or `src/world/`.
- **Core UI & Dynamic Design Tokens:**
  - `src/core/ui/mod.rs` — UI plugin wiring + `egui_premul_linear.wesl` premultiplied shader fix.
  - `src/core/ui/theme_palette.rs` — `UiPalette` derived from `AppearanceCfg`, cached via `theme_palette::current()`.
  - `src/core/ui/theme.rs`, `src/core/ui/widgets.rs`, `src/core/ui/fonts.rs`, `src/core/ui/icons.rs`.
  - Overlays & controls: `src/core/ui/hud.rs`, `src/core/ui/pause.rs`, `src/core/ui/pause_widgets.rs`, `src/core/ui/exit_modal.rs`, `src/core/ui/update_modal.rs`, `src/core/ui/update_modal_card.rs`, `src/core/ui/palette.rs`, `src/core/ui/animated_bg.rs`, `src/core/ui/time_select.rs`, `src/core/ui/time_select_toggles.rs`, `src/core/ui/crosshair.rs`, `src/core/ui/crosshair_preview.rs`, `src/core/ui/scope/`, `src/core/ui/sandbox_overlay.rs`.
- **Screen Submodules:** `src/core/ui/menu/`, `src/core/ui/settings/`, `src/core/ui/appearance/`, `src/core/ui/results/`, `src/core/ui/task_select/`, `src/core/ui/sens_finder/`, `src/core/ui/flick_assist/`.

## 3D Props & Arenas
- **Props:** `src/props/mod.rs`, `src/props/targets.rs`, `src/props/target_glow.rs`, `src/props/gun.rs`, `src/props/environment.rs`, `src/props/particles.rs`.
- **Worlds:** `src/world/mod.rs`, `src/world/default_arena.rs`, `src/world/default_arena_night.rs`, `src/world/cylinder_arena.rs`, `src/world/open_horizon_arena.rs`, `src/world/tenz_corridor_arena.rs`, `src/world/superflicks_arena/`.

## Tasks (`src/tasks/mod.rs`)
Registered in one place via `register_tasks!(...)`. Strict isolation: no cross-task imports; tasks read `Settings` read-only and never draw egui directly (see `docs/ADDING_A_TASK.md`).
- `src/tasks/sandbox/`, `src/tasks/gridshot/`, `src/tasks/sixshot/`, `src/tasks/spidershot/`, `src/tasks/tracking_follow/`, `src/tasks/tracking_shoot/`, `src/tasks/flick/`, `src/tasks/peek_exercise/`, `src/tasks/cylinder_micro/`, `src/tasks/multishot_ultimate/`, `src/tasks/micro_adjust/`, `src/tasks/superflicks/`, `src/tasks/vct_tenz/`, `src/tasks/headshot_precision/`.

## Tooling, CI & Release Automation
- **Cross-chat sync:** `scripts/dev/sync-check.mjs` (upstream, tags, dirty tree, `.git/ai-sync-checkpoint.json`, architecture map drift).
- **Release CLI:** `scripts/release/release-tool.mjs` (`next`, `bump`, `notes`, `prepare`, `publish`, `checksum`, `verify`). See `PUBLISH.md`.
- **GitHub Actions:** `.github/workflows/ci.yml` (push/PR gates) and `.github/workflows/release.yml` (Linux AppImage + Windows `.zip` builds & GitHub Release publish on `v*` tags).
- **Local Packaging:** `packaging/build-appimage.sh` (Linux AppImage) and `build_windows.sh` (`cargo-xwin` Windows cross-compile; see `CROSS_COMPILE.md`).
