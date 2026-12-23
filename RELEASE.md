# AimRust v0.1.6

**Adds Flick Assist real-time visual coaching overlays, Flick Anatomy post-run kinematic breakdown and 2D trajectory replay, and fixes a Windows startup icon deadlock.**

Released 2026-12-23 · [Full changelog](https://github.com/MichaelX17/AimRust/blob/production/CHANGELOG.md) · [Compare v0.1.5...v0.1.6](https://github.com/MichaelX17/AimRust/compare/v0.1.5...v0.1.6)

## Highlights
- add Flick Assist coaching overlays and Flick Anatomy post-run replay

## Fixed & Improved
- avoid Windows icon SendMessageW deadlock and silence Windows audio_worker warnings

## Maintenance & Tooling
- Routine repository and packaging upkeep.

## Upgrade Notes
- Existing `settings.toml` and `scores.toml` files are forward-compatible (`#[serde(default)]`).
- Portable mode remains supported via `portable.ini` or an adjacent `AimRust.config/` directory.

## Download

| Platform | Artifact | SHA-256 |
| :--- | :--- | :--- |
| Linux (x86_64) | `AimRust-0.1.6-x86_64.AppImage` | *(Generated on release build)* |
| Windows (x86_64) | `AimRust-0.1.6-windows-x86_64.zip` | *(Generated on release build)* |

## Verification
- Verified with `cargo check`, `cargo clippy`, `cargo test`, and `node scripts/release/release-tool.mjs verify`.
