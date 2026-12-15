# AimRust — Project Status

> **Last updated:** 2026-12-14  
> **Active branch:** `production`  
> **Version:** `0.1.3` (`Cargo.toml`)  
> **Read this first** (after `node scripts/dev/sync-check.mjs`) at the start of every AI session.

## Current Baseline
- **Stack:** Single-binary Rust crate (`edition = "2024"`), `bevy = "=0.20.1"` (minimal features, no `bevy_ui`), `bevy_egui = "=0.43.1"`, `serde = "=1.0.229"`, `toml = "=1.2.1"`, `dirs = "=7.0.0"`.
- **Codebase size:** 146 `.rs` files (~31.8k LOC) across `src/{main.rs,core,props,tasks,world}`.
- **Registered tasks (14):** `sandbox`, `gridshot`, `sixshot`, `spidershot`, `tracking_follow`, `tracking_shoot`, `flick`, `peek_exercise`, `cylinder_micro`, `multishot_ultimate`, `micro_adjust`, `superflicks`, `vct_tenz`, `headshot_precision`.
- **Tests:** 24 `#[test]` unit tests (`cargo test` passing).
- **CI/CD & Releases:**
  - `.github/workflows/ci.yml` — runs `release-tool.mjs verify`, `cargo check`, `cargo clippy`, `cargo test` on `production`.
  - `.github/workflows/release.yml` — triggered on `v*` tags; builds Linux AppImage (`x86_64`) and Windows `.zip` (`x86_64`), computes SHA-256 checksums, and publishes GitHub Releases with zero-emoji notes.
  - `scripts/release/release-tool.mjs` — zero-dep SemVer release CLI (see `PUBLISH.md`).
  - `scripts/dev/sync-check.mjs` — zero-dep cross-chat sync & drift catcher.

## Verification Commands
```bash
node scripts/dev/sync-check.mjs
node scripts/release/release-tool.mjs verify --check-notes
cargo check
cargo clippy
cargo test
```

## Active Harness & Verification Scripts
- `.agents/rules/project.md` — always-on production safety, no-`rm` `.trash_backup/`, sync, and token-efficiency rules.
- `.agents/rules/{rust-bevy,task-module,egui-boundary}.md` — glob-scoped domain rules.
- `.agents/skills/{backend,design,structure,debug}/scripts/*.py` — zero-dependency Python 3 checks.

## Known Drifts & Hotspot Watchlist
- **>600 LOC watchlist (0 files >1,000 LOC):** `src/core/ui/settings/sections.rs` (967 LOC) and `src/core/ui/theme.rs` (938 LOC). All 21 >300-LOC files are baselined in `.agents/skills/structure/scripts/verify_structure.py`.
- **First release tag pending:** No `v*` git tag exists yet; next automated release from `0.1.3` defaults to `v0.1.4` (or tag `v0.1.3` explicitly if desired).
- **Ignored historical paths:** `Prompt/` (never read/edit), `design_bible.md`, `docs/Refactor_Prompts/`, and `.trash_backup/`.
