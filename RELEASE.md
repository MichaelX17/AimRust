# AimRust v0.1.3

**Adaptive Sensitivity Finder, UI alignment polish, and packaging metadata synchronization.**

Released 2026-12-12 · [Full changelog](https://github.com/MichaelX17/AimRust/blob/production/CHANGELOG.md) · [Release v0.1.3](https://github.com/MichaelX17/AimRust/releases/tag/v0.1.3)

## Highlights
- Added the Adaptive Sensitivity Finder workflow with live drill HUD, scoring, optimization insights, and session history.
- Added new training modes including Superflicks, VCT TenZ, and Headshot Precision.

## Fixed & Improved
- Improved UI layout alignment across menu, settings, and results screens.
- Synchronized Linux packaging metadata across desktop entry, AppStream metainfo, and AppImage Hub manifest.

## Maintenance & Tooling
- Updated documentation and AI engineering harness rules for low-token verification.

## Upgrade Notes
- Existing `settings.toml` and `scores.toml` files are forward-compatible (`#[serde(default)]`).
- Portable mode remains supported via `portable.ini` or an adjacent `AimRust.config/` directory.

## Download

| Platform | Artifact | SHA-256 |
| :--- | :--- | :--- |
| Linux (x86_64) | `AimRust-0.1.3-x86_64.AppImage` | *(Generated on release build)* |
| Windows (x86_64) | `AimRust-0.1.3-windows-x86_64.zip` | *(Generated on release build)* |

## Verification
- Verified with `cargo check`, `cargo clippy`, `cargo test`, and `node scripts/release/release-tool.mjs verify`.
