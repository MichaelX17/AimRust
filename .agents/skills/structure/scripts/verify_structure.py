#!/usr/bin/env python3
"""Zero-dependency verifier for AimRust module size (<=300 LOC), task isolation, and docs health."""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
SOFT_LOC_LIMIT = 300

# Baseline ceilings for pre-existing >300 LOC files (v0.1.3).
# These files must not grow past their baseline; remove entries as files are split.
EXISTING_LOC_BASELINE: dict[str, int] = {
    "src/core/audio.rs": 310,
    "src/core/audio_worker.rs": 380,
    "src/core/config.rs": 560,
    "src/core/ui/animated_bg.rs": 410,
    "src/core/ui/appearance/controls.rs": 460,
    "src/core/ui/appearance/presets.rs": 360,
    "src/core/ui/menu/hero_stage.rs": 355,
    "src/core/ui/menu/mod.rs": 345,
    "src/core/ui/palette.rs": 430,
    "src/core/ui/settings/chrome.rs": 505,
    "src/core/ui/settings/gun.rs": 505,
    "src/core/ui/settings/panorama.rs": 590,
    "src/core/ui/settings/sections.rs": 975,
    "src/core/ui/settings/state.rs": 380,
    "src/core/ui/theme.rs": 940,
    "src/core/ui/theme_palette.rs": 485,
    "src/core/ui/widgets.rs": 315,
    "src/props/gun.rs": 360,
    "src/props/targets.rs": 315,
    "src/world/superflicks_arena/meshes.rs": 330,
    "src/world/tenz_corridor_arena.rs": 330,
}

REQUIRED_DOCS = (
    "docs/STATUS.md",
    "docs/ARCHITECTURE_MAP.md",
    "docs/AI_WORKFLOW.md",
    "docs/BACKLOG.md",
)


def check_loc_limits() -> tuple[list[str], list[tuple[str, int]]]:
    errors: list[str] = []
    hotspots: list[tuple[str, int]] = []

    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        lines = len(path.read_text(encoding="utf-8").splitlines())
        if lines > SOFT_LOC_LIMIT:
            hotspots.append((rel, lines))
            ceiling = EXISTING_LOC_BASELINE.get(rel, SOFT_LOC_LIMIT)
            if lines > ceiling:
                errors.append(f"{rel}: {lines} LOC exceeds ceiling {ceiling} (split module)")
    return errors, hotspots


def check_task_isolation() -> list[str]:
    errors: list[str] = []
    tasks_dir = ROOT / "src" / "tasks"
    task_names = {
        p.parent.name
        for p in tasks_dir.glob("*/mod.rs")
        if p.parent.name != "_template"
    }
    import_pat = re.compile(r"\bcrate::tasks::([a-zA-Z0-9_]+)\b")

    for task in sorted(task_names):
        for path in sorted((tasks_dir / task).rglob("*.rs")):
            rel = path.relative_to(ROOT).as_posix()
            for lineno, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
                stripped = line.strip()
                if stripped.startswith("//"):
                    continue
                for m in import_pat.finditer(stripped):
                    target = m.group(1)
                    if target != task and target in task_names:
                        errors.append(f"{rel}:{lineno}: cross-task import `crate::tasks::{target}`")
    return errors


def check_docs() -> list[str]:
    errors: list[str] = []
    for rel in REQUIRED_DOCS:
        path = ROOT / rel
        if not path.exists() or path.stat().st_size == 0:
            errors.append(f"Missing or empty harness doc: {rel}")
    return errors


def check_release_parity() -> list[str]:
    script = ROOT / "scripts" / "release" / "release-tool.mjs"
    if not script.exists():
        return []
    proc = subprocess.run(
        ["node", str(script), "verify"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    if proc.returncode != 0:
        msg = (proc.stderr or proc.stdout).strip() or "release-tool.mjs verify failed"
        return [f"Release parity check failed: {msg}"]
    return []


def main() -> int:
    parser = argparse.ArgumentParser(description="Verify AimRust module structure, LOC caps, task isolation, and docs.")
    parser.add_argument("--report-hotspots", action="store_true", help="List all files currently >300 LOC.")
    args = parser.parse_args()

    errors: list[str] = []
    loc_errs, hotspots = check_loc_limits()
    errors.extend(loc_errs)
    errors.extend(check_task_isolation())
    errors.extend(check_docs())
    errors.extend(check_release_parity())

    if errors:
        print(f"[structure] FAIL ({len(errors)} error(s)):")
        for e in errors:
            print(f"  ERROR: {e}")
        return 1

    print(f"[structure] LOC caps, task isolation, and docs health: PASS ({len(hotspots)} baselined >300-LOC hotspots)")
    if args.report_hotspots:
        for rel, lines in sorted(hotspots, key=lambda x: -x[1]):
            print(f"  {lines:4d} LOC  {rel}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
