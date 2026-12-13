---
name: debug
description: Fast low-token compiler, clippy, unit test, and TOML config triage for AimRust. Use when diagnosing build failures, Bevy 0.20 API mismatches, clippy warnings, or corrupted settings/scores files.
---

# AimRust Debug & Triage Skill

## Scope
- Enforces `AGENTS.md`'s **single-error verification loop**: fix only the **first** compiler error, then re-check.
- Keeps compiler/clippy/test output compact so error logs do not bloat chat context.
- Validates local `settings.toml` / `scores.toml` syntax without launching the binary.

## Common Bevy 0.20 Pitfalls
- `Query::single()` returns `Result`, not the component directly — use `let Ok(x) = q.single() else { return; };`.
- Events are **messages** (`MessageReader`/`MessageWriter`), not `EventReader`/`EventWriter`.
- `bevy` is compiled with `default-features = false` — check `Cargo.toml` before assuming a Bevy feature or module is enabled.
- If a Bevy 0.20.1 API is unclear, inspect `~/.cargo/registry/src/*/bevy-0.20.1/` rather than guessing.

## Verification & Triage Commands
```bash
# Default: fast `cargo check` showing only the first error
python3 .agents/skills/debug/scripts/triage.py

# Include clippy (-D warnings) and unit tests
python3 .agents/skills/debug/scripts/triage.py --clippy --test

# Validate a TOML config/scores file
python3 .agents/skills/debug/scripts/triage.py --check-toml path/to/settings.toml
```
