# AimRust — Project Status

> **Last updated:** 2026-12-12  
> **Branch:** `production`  
> **Version:** `0.1.3` (`Cargo.toml`)  
> **Read this first** at the start of every AI session before scanning the codebase.

## Current Baseline
- **Stack:** Single-binary Rust crate (`edition = "2024"`), `bevy = "=0.20.1"` (minimal features, no `bevy_ui`), `bevy_egui = "=0.43.1"`, `serde = "=1.0.229"`, `toml = "=1.2.1"`, `dirs = "=7.0.0"`.
- **Codebase size:** 131 `.rs` files (~27.5k LOC) across `src/{main.rs,core,props,tasks,world}`.
- **Registered tasks (14):** `sandbox`, `gridshot`, `sixshot`, `spidershot`, `tracking_follow`, `tracking_shoot`, `flick`, `peek_exercise`, `cylinder_micro`, `multishot_ultimate`, `micro_adjust`, `superflicks`, `vct_tenz`, `headshot_precision`.
- **Tests:** 17 `#[test]` unit tests across 13 `#[cfg(test)]` modules (no `tests/` integration dir).
- **CI/CD:** None (`.github/` absent). Releases are built locally via `packaging/build-appimage.sh` (Linux AppImage) and `build_windows.sh` (`cargo-xwin` Windows MSVC).

## Verification Commands
```bash
cargo check
cargo clippy --all-targets -- -D warnings
cargo test
```

## Active Harness & Verification Scripts
- `.agents/rules/project.md` — always-on production safety, no-`rm` backup, and token-efficiency rules.
- `.agents/rules/{rust-bevy,task-module,egui-boundary}.md` — glob-scoped domain rules.
- `.agents/skills/{backend,design,structure,debug}/scripts/*.py` — zero-dependency Python 3 checks.

## Known Drifts & Watchouts
- **Packaging version drift:** `packaging/.appimage-hub.json` is still at `0.1.0` while `Cargo.toml`, `.desktop`, and `.metainfo.xml` are at `0.1.2`.
- **300-LOC hotspots:** 21 files exceed the 300-LOC guideline (14 in `src/core/ui/`, topped by `settings/sections.rs` at 967 LOC and `theme.rs` at 926 LOC). Tracked as baseline in `.agents/skills/structure/scripts/verify_structure.py` so no new bloat slips in.
- **Ignored historical files:** `Prompt/` (never read/edit), `design_bible.md` (pre-v0.1.2), and `MEMORY.md` Section 4 (pre-v0.1.2 UI) are gitignored and superseded by live code + `docs/`.
