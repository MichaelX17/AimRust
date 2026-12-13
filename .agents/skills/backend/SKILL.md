---
name: backend
description: Core Bevy engine, TOML persistence (settings/scores), aim task logic, and packaging parity checks for AimRust. Use when modifying src/core/ (non-UI), src/tasks/, src/props/, src/world/, Cargo.toml, or packaging/.
---

# AimRust Backend & Core Engine Skill

## Scope
- Engine core: `src/core/` (state, round, score, hit/raycast, audio, camera, input, Discord IPC).
- Local TOML persistence: `src/core/paths.rs`, `src/core/config.rs` (`settings.toml`), `src/core/storage.rs` (`scores.toml`).
- Aim tasks: `src/tasks/*/mod.rs` registered via `register_tasks!(...)` in `src/tasks/mod.rs`.
- Packaging & release metadata: `Cargo.toml`, `packaging/`, `build_windows.sh`.

## Invariants
1. **Pinned crates:** Keep `bevy = "=0.20.1"`, `bevy_egui = "=0.43.1"`, `serde = "=1.0.229"`, `toml = "=1.2.1"`, `dirs = "=7.0.0"` exact in `Cargo.toml`.
2. **Bevy 0.20 APIs:** Use `MessageReader`/`MessageWriter` (not `EventReader`/`EventWriter`) and `let Ok(x) = q.single() else { return; };` (no `.unwrap()`/`.expect()` outside `#[cfg(test)]`).
3. **TOML compatibility:** Every persisted `Deserialize` struct in `config.rs` and `storage.rs` must carry `#[serde(default)]` and preserve atomic `.toml.tmp` + rename writes and `.toml.bak` corruption fallback.
4. **Task registry parity:** Every `src/tasks/<name>/mod.rs` (except `_template`) must appear in `register_tasks!(...)` in `src/tasks/mod.rs`.
5. **Version parity:** `Cargo.toml` version should match `packaging/io.github.michaelx17.AimRust.desktop`, `packaging/io.github.michaelx17.AimRust.metainfo.xml`, and `packaging/.appimage-hub.json`.

## Verification
Run the zero-dependency verifier before `cargo check`:
```bash
python3 .agents/skills/backend/scripts/verify_core.py
```
Pass `--strict` to fail on packaging version drift warnings as well.
