# AimRust — Backlog & Technical Debt

> Prioritized queue of real repo work items. Update as items are completed or discovered.

## P0 — Release & Packaging Parity
- [ ] Sync `packaging/.appimage-hub.json` version and asset filename from `0.1.0` to `0.1.2` (matches `Cargo.toml`, `.desktop`, and `.metainfo.xml`).

## P1 — Harness & Agent Hygiene
- [ ] Update `.agents/skills/add-ui-screen/SKILL.md` to reference dynamic `UiPalette` / `widgets::*()` accessors instead of pre-v0.1.2 static constants.
- [ ] Add a lightweight `.github/workflows/ci.yml` running `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and the `.agents/skills/*/scripts/*.py` harness checks on push/PR.

## P2 — Module Splits (>300 LOC Guideline)
Highest-priority UI & core hotspots to split into focused submodules when touched:
- [ ] `src/core/ui/settings/sections.rs` (967 LOC)
- [ ] `src/core/ui/theme.rs` (926 LOC)
- [ ] `src/core/ui/settings/panorama.rs` (582 LOC)
- [ ] `src/core/config.rs` (554 LOC)
- [ ] `src/core/ui/settings/gun.rs` (499 LOC) & `chrome.rs` (497 LOC)
- [ ] `src/core/ui/theme_palette.rs` (477 LOC)
- [ ] `src/core/ui/appearance/controls.rs` (452 LOC)

## P3 — Test Coverage
- [ ] Add unit tests for `src/core/storage.rs` (`scores.toml` round-trip, 28-record cap, DOA skip, corrupt `.bak` recovery).
- [ ] Add unit tests for `src/core/hit.rs` / `hit_zone.rs` scoring edge cases.
- [ ] Add `rustfmt.toml` / `clippy.toml` if team formatting or lint thresholds are standardized.
