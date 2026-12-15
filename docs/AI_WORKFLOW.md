# AimRust — Low-Token AI Workflow

> Standard operating procedure for AI agents working in this repo to stay fast, accurate, and token-efficient.

## 1. Sync & Orient (Session Start)
1. Run `node scripts/dev/sync-check.mjs` (add `--fetch` before pushing or releasing) to catch remote pushes from other chats, unpushed commits, dirty files, and architecture-map drift.
2. Read `docs/STATUS.md` (current version, baseline, known drifts).
3. Read `docs/ARCHITECTURE_MAP.md` when locating modules, then jump straight to target files with ranged reads (≤ 200 lines).
4. Once caught up on workspace state, run `node scripts/dev/sync-check.mjs --mark` to update `.git/ai-sync-checkpoint.json`.

## 2. Delegate Broad Exploration
- Use read-only subagents (`research`) for multi-directory audits, cross-cutting symbol hunts, or unfamiliar subsystem surveys so raw search output stays out of the main chat context.

## 3. Fast Pre-Flight & Edit Loop
1. Load the relevant domain skill when editing:
   - Core engine / TOML persistence / tasks / packaging → `.agents/skills/backend/SKILL.md`
   - egui screens / `UiPalette` / widgets → `.agents/skills/design/SKILL.md`
   - Module layout / splitting large files / task isolation → `.agents/skills/structure/SKILL.md`
   - Compiler errors / clippy / runtime or TOML issues → `.agents/skills/debug/SKILL.md`
2. Prefer cohesive submodules over growing >600-LOC watchlists (`sections.rs`, `theme.rs`).
3. Follow the **single-error verification loop**: edit → `cargo check` → fix only the **first** error → repeat.
4. Before reporting "done", run:
   ```bash
   python3 .agents/skills/backend/scripts/verify_core.py
   python3 .agents/skills/design/scripts/verify_ui.py
   python3 .agents/skills/structure/scripts/verify_structure.py
   node scripts/release/release-tool.mjs verify --check-notes
   cargo check
   cargo clippy
   cargo test
   ```

## 4. Safety & Rollback Discipline
- **No `rm`:** Never delete project or config files with `rm`/`rm -rf`. Move superseded files into `.trash_backup/<YYYYMMDD-HHMMSS>/` (gitignored) or use `git mv`.
- **Never touch `Prompt/`:** Historical scaffolding, excluded from build and AI context.
- **Keep dependencies pinned:** Never bump or add crates in `Cargo.toml` without explicit user approval.

## 5. One-Command Release & Wrap-Up
- Update `docs/STATUS.md`, `docs/BACKLOG.md`, and `docs/ARCHITECTURE_MAP.md` (if files were added/moved) in 1–3 lines.
- To ship a release from `production`, preview with `node scripts/release/release-tool.mjs publish patch --summary "..." --dry-run` and publish without `--dry-run`. Full details in `PUBLISH.md`.
