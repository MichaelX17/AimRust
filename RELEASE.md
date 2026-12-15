# AimRust v0.1.4

**Game-aware CS2/Valorant/Apex sensitivity settings, custom ADS sights, and task roster cleanup.**

Released 2026-12-15 · [Full changelog](https://github.com/MichaelX17/AimRust/blob/production/CHANGELOG.md) · [Compare v0.1.3...v0.1.4](https://github.com/MichaelX17/AimRust/compare/v0.1.3...v0.1.4)

## Highlights
- game-aware sensitivity settings, ADS sights, release tooling, and task cleanup

## Fixed & Improved
- No standalone bug fixes recorded in this release.

## Maintenance & Tooling
- Routine repository and packaging upkeep.

## Upgrade Notes
- Existing `settings.toml` and `scores.toml` files are forward-compatible (`#[serde(default)]`).
- Portable mode remains supported via `portable.ini` or an adjacent `AimRust.config/` directory.

## Download

| Platform | Artifact | SHA-256 |
| :--- | :--- | :--- |
| Linux (x86_64) | `AimRust-0.1.4-x86_64.AppImage` | *(Generated on release build)* |
| Windows (x86_64) | `AimRust-0.1.4-windows-x86_64.zip` | *(Generated on release build)* |

## Verification
- Verified with `cargo check`, `cargo clippy`, `cargo test`, and `node scripts/release/release-tool.mjs verify`.
