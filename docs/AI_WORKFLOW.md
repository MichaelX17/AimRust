# AimRust — Low-Token AI Workflow

> Standard operating procedure for AI agents working in this repo to stay fast, accurate, and token-efficient.

## 1. Session Boot (≤ 3 reads)
1. Read `docs/STATUS.md` (current version, baseline, known drifts).
2. Read `docs/ARCHITECTURE_MAP.md` only if you need to locate modules.
3. Jump directly to the target files with ranged reads (≤ 200 lines per call). Do **not** run broad recursive directory listings or read whole >300-LOC files when you only need one function.

## 2. Delegate Broad Exploration
- Use read-only subagents (`research`) for multi-directory audits, cross-cutting symbol hunts, or unfamiliar subsystem surveys so raw search output stays out of the main chat context.
- Keep main-chat reads focused on the exact files being edited.

## 3. Fast Pre-Flight & Edit Loop
1. Before editing, check whether a domain skill applies:
   - Core engine / TOML persistence / tasks / packaging → `.agents/skills/backend/SKILL.md`
   - egui screens / `UiPalette` / widgets → `.agents/skills/design/SKILL.md`
   - Module layout / splitting large files / task isolation → `.agents/skills/structure/SKILL.md`
   - Compiler errors / clippy / runtime or TOML issues → `.agents/skills/debug/SKILL.md`
2. Edit → run the relevant zero-dep Python verification script (sub-second) → run `cargo check`.
3. Follow the **single-error verification loop**: fix only the **first** compiler error, then re-run `cargo check`. Never stack speculative fixes.
4. Before reporting "done", run:
   ```bash
   python3 .agents/skills/backend/scripts/verify_core.py
   python3 .agents/skills/design/scripts/verify_ui.py
   python3 .agents/skills/structure/scripts/verify_structure.py
   cargo check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```

## 4. Safety & Rollback Discipline
- **No `rm`:** Never delete project or config files with `rm`/`rm -rf`. Move superseded files into `.backups/<YYYYMMDD-HHMMSS>/` (gitignored) or use `git mv`.
- **Never touch `Prompt/`:** Historical scaffolding, excluded from build and AI context.
- **Keep dependencies pinned:** Never bump or add crates in `Cargo.toml` without explicit user approval.

## 5. Session Wrap-Up
- If you added a task, changed architecture, fixed a tracked drift, or altered test counts/versions, update `docs/STATUS.md` and `docs/BACKLOG.md` (and `docs/ARCHITECTURE_MAP.md` if module boundaries changed) in 1–3 lines.
