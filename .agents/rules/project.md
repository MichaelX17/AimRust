---
trigger: always_on
---

# AimRust — Project Safety & Low-Token Engineering Rules

Complements root `AGENTS.md` and glob-scoped rules (`rust-bevy.md`, `task-module.md`, `egui-boundary.md`).

## 1. Production Safety Invariants
- **Pinned dependencies:** `bevy = "=0.20.1"`, `bevy_egui = "=0.43.1"`, `serde = "=1.0.229"`, `toml = "=1.2.1"`, `dirs = "=7.0.0"`. Never bump, unpin, or add crates without explicit user approval.
- **No panics in systems:** Never use `.unwrap()` or `.expect()` in Bevy systems or runtime code (allowed only inside `#[cfg(test)]`). Use `let Ok(x) = ... else { return; };`.
- **TOML persistence safety (`settings.toml`, `scores.toml`):**
  - Keep `#[serde(default)]` on persisted structs in `src/core/config.rs` and `src/core/storage.rs` so existing configs never break on upgrade.
  - Preserve atomic `.toml.tmp` + rename writes and `.toml.bak` corruption fallback.
- **Strict UI & task boundaries:**
  - All UI lives in `src/core/ui/` via `bevy_egui`. Never add `bevy_ui`, `Node`, or `Text2d`, and never import `egui` in `src/tasks/` or `src/world/`.
  - Tasks in `src/tasks/` must remain self-contained (no cross-task imports; read `Settings` read-only).
- **Protected paths:** Never read, modify, or delete anything in `Prompt/`.
- **Release & branch safety:** Live branch is `production`. Never hand-edit version numbers across files — use `node scripts/release/release-tool.mjs`. `RELEASE.md` and `CHANGELOG.md` must contain **strictly zero emojis**.

## 2. No-`rm` Backup Rule
- **Never run `rm` or `rm -rf`** on tracked files, user configs, assets, or docs.
- Move superseded files to `.trash_backup/<YYYYMMDD-HHMMSS>/` (gitignored) with `mkdir -p` + `mv`, or rename via `git mv`.

## 3. Token-Efficiency & Sync Rules
- **Sync & orient first:** Run `node scripts/dev/sync-check.mjs` at session start (add `--fetch` before pushing/releasing), then read `docs/STATUS.md` (and `docs/ARCHITECTURE_MAP.md` when locating modules).
- **Avoid bloat:** Never read `Cargo.lock`, `target/`, `dist/`, or `.trash_backup/`. Use ranged reads (≤200 lines) on >300-LOC files and delegate wide surveys to read-only `research` subagents.
- **Zero-dep scripts first:** Run `.agents/skills/{backend,design,structure,debug}/scripts/*.py` and `node scripts/release/release-tool.mjs verify` before full `cargo clippy` / `cargo test`.
- **Single-error loop:** On compiler failures, fix only the **first** error (`cargo check`), then re-check. Never stack speculative fixes.
