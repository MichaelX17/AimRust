---
trigger: always_on
---

# AimRust — Project Safety & Low-Token Engineering Rules

Complements root `AGENTS.md` and the glob-scoped rules (`rust-bevy.md`, `task-module.md`, `egui-boundary.md`).

## 1. Production Safety Invariants
- **Pinned dependencies:** `bevy = "=0.20.1"`, `bevy_egui = "=0.43.1"`, `serde = "=1.0.229"`, `toml = "=1.2.1"`, `dirs = "=7.0.0"`. Never bump, unpin, or add crates without explicit user approval.
- **No panics in systems:** Never use `.unwrap()` or `.expect()` in Bevy systems or runtime code (allowed only inside `#[cfg(test)]`). Use `let Ok(x) = ... else { return; };`.
- **TOML persistence safety (`settings.toml`, `scores.toml`):**
  - Keep `#[serde(default)]` on all persisted structs in `src/core/config.rs` and `src/core/storage.rs` so existing user configs never break on upgrade.
  - Preserve atomic `.toml.tmp` + rename writes and `.toml.bak` corruption fallback.
- **Strict UI & task boundaries:**
  - All UI lives in `src/core/ui/` via `bevy_egui`. Never add `bevy_ui`, `Node`, or `Text2d`, and never import `egui` in `src/tasks/` or `src/world/`.
  - Tasks in `src/tasks/` must remain self-contained (no cross-task imports; read `Settings` read-only).
- **Protected paths:** Never read, modify, or delete anything in `Prompt/`.
- **Release parity:** When bumping `Cargo.toml` version, keep `packaging/` metadata (`.desktop`, `.metainfo.xml`, `.appimage-hub.json`) and runtime asset staging in sync.

## 2. No-`rm` Backup Rule
- **Never run `rm` or `rm -rf`** on tracked files, user configs, assets, or docs.
- When removing or replacing files, move them to `.backups/<YYYYMMDD-HHMMSS>/` (gitignored) with `mkdir -p` + `mv`, or rename via `git mv`.

## 3. Token-Efficiency Rules
- **Boot from docs:** Read `docs/STATUS.md` (and `docs/ARCHITECTURE_MAP.md` when locating modules) before scanning directories.
- **Ranged reads:** Read ≤200 lines at a time when inspecting large files; avoid full-file dumps of >300-LOC modules.
- **Subagents for wide scans:** Delegate multi-directory searches or unfamiliar subsystem surveys to read-only `research` subagents so raw search output stays out of main chat context.
- **Zero-dep scripts first:** Run `.agents/skills/{backend,design,structure,debug}/scripts/*.py` for instant invariant checks before running full `cargo clippy` / `cargo test`.
- **Single-error loop:** On compiler failures, fix only the **first** error (`cargo check`), then re-check. Never stack speculative fixes.
