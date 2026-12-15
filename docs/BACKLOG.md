# AimRust — Backlog & Technical Debt

> Prioritized queue of real repo work items. Update as items are completed or discovered.

## P1 — High-Value / Low-Risk Improvements
- [ ] Add unit tests for `src/core/storage.rs` (`scores.toml` round-trip, 28-record cap, DOA skip, corrupt `.bak` recovery).
- [ ] Add `#[serde(default)]` to `RoundRecord` and `BestRecord` in `src/core/storage.rs` for full forward/backward TOML compatibility.
- [ ] Tag and publish the next AimRust release via `node scripts/release/release-tool.mjs publish` to exercise `.github/workflows/release.yml` (Linux AppImage + Windows `.zip`).

## P2 — Module Splits (>600 LOC Watchlist & >300 LOC Guideline)
Highest-priority UI & core files to split into focused submodules when touched:
- [ ] `src/core/ui/settings/sections.rs` (967 LOC)
- [ ] `src/core/ui/theme.rs` (938 LOC)
- [ ] `src/core/ui/settings/panorama.rs` (582 LOC)
- [ ] `src/core/config.rs` (554 LOC)
- [ ] `src/core/ui/settings/gun.rs` (499 LOC) & `src/core/ui/settings/chrome.rs` (497 LOC)
- [ ] `src/core/ui/theme_palette.rs` (477 LOC)
- [ ] `src/core/ui/appearance/controls.rs` (452 LOC)

## P3 — Test Coverage & Enhancements
- [ ] Add unit tests for `src/core/hit.rs` / `src/core/hit_zone.rs` scoring edge cases.
- [ ] Add `rustfmt.toml` / `clippy.toml` if team formatting or lint thresholds are standardized.
