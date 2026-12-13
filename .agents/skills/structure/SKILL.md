---
name: structure
description: Module hygiene, 300-LOC file-size enforcement, task isolation, and docs/ harness health checks for AimRust. Use when refactoring, splitting large files, or adding new modules.
---

# AimRust Structure & Module Hygiene Skill

## Scope
- Enforces the 300-LOC soft guideline (`AGENTS.md` Hard Rule #6) across `src/`.
- Enforces strict isolation between task folders under `src/tasks/<name>/`.
- Verifies Layer 1 documentation (`docs/STATUS.md`, `docs/ARCHITECTURE_MAP.md`, `docs/AI_WORKFLOW.md`, `docs/BACKLOG.md`) stays intact.

## Invariants
1. **No new >300-LOC files:** New files under `src/` must stay ≤300 lines. Existing >300-LOC hotspots are tracked in a baseline ceiling inside `scripts/verify_structure.py` so they cannot grow further; when you split one, lower or remove its baseline entry.
2. **Task isolation:** A task in `src/tasks/<a/>` must never import another task `src/tasks/<b/>`. Shared code belongs in `src/core/` or `src/props/`.
3. **No `Prompt/` coupling:** Never reference or move code into `Prompt/`.
4. **Docs freshness:** Update `docs/STATUS.md` and `docs/ARCHITECTURE_MAP.md` whenever modules or tasks are added/removed.

## Verification
Run the zero-dependency structure checker:
```bash
python3 .agents/skills/structure/scripts/verify_structure.py
```
Pass `--report-hotspots` to list all currently tracked >300-LOC files sorted by line count.
