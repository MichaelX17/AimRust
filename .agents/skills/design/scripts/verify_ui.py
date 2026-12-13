#!/usr/bin/env python3
"""Zero-dependency verifier for AimRust's egui boundary and UiPalette token hygiene."""

from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]

COLOR_ALLOWLIST_PREFIXES = (
    "src/core/ui/theme.rs",
    "src/core/ui/theme_palette.rs",
    "src/core/ui/palette.rs",
    "src/core/ui/appearance/",
    "src/core/ui/animated_bg.rs",
    "src/core/ui/crosshair",
    "src/core/ui/mod.rs",
    "src/core/ui/icons.rs",
    "src/core/ui/scope.rs",
)


def strip_cfg_test(text: str) -> str:
    idx = text.find("#[cfg(test)]")
    return text if idx == -1 else text[:idx]


def main() -> int:
    parser = argparse.ArgumentParser(description="Verify AimRust egui UI boundaries and color token hygiene.")
    parser.add_argument("--show-colors", action="store_true", help="Print hardcoded Color32 calls outside theme/palette modules.")
    args = parser.parse_args()

    errors: list[str] = []
    raw_colors: list[str] = []

    bevy_ui_pat = re.compile(r"\b(bevy_ui|bevy::ui|Text2d)\b")
    egui_import_pat = re.compile(r"\b(bevy_egui|egui::)\b")
    raw_color_pat = re.compile(r"Color32::from_(rgb|rgba|hex)\w*\s*\(")

    for path in sorted((ROOT / "src").rglob("*.rs")):
        rel = path.relative_to(ROOT).as_posix()
        code = strip_cfg_test(path.read_text(encoding="utf-8"))

        for lineno, line in enumerate(code.splitlines(), 1):
            stripped = line.strip()
            if stripped.startswith("//"):
                continue

            if bevy_ui_pat.search(stripped):
                errors.append(f"{rel}:{lineno}: forbidden bevy_ui/Text2d reference: `{stripped[:80]}`")

            if (rel.startswith("src/tasks/") or rel.startswith("src/world/")) and egui_import_pat.search(stripped):
                errors.append(f"{rel}:{lineno}: egui usage outside src/core/ui/: `{stripped[:80]}`")

            if rel.startswith("src/core/ui/") and not rel.startswith(COLOR_ALLOWLIST_PREFIXES):
                if raw_color_pat.search(stripped):
                    raw_colors.append(f"{rel}:{lineno}: `{stripped[:80]}`")

    if errors:
        print(f"[design] FAIL ({len(errors)} boundary violation(s)):")
        for e in errors:
            print(f"  ERROR: {e}")
        return 1

    print("[design] UI boundary (zero bevy_ui, zero egui in tasks/world): PASS")
    print(f"[design] Raw Color32::from_* calls outside theme/palette/appearance: {len(raw_colors)}")
    if args.show_colors and raw_colors:
        for item in raw_colors[:30]:
            print(f"  INFO:  {item}")
        if len(raw_colors) > 30:
            print(f"  ... and {len(raw_colors) - 30} more")
    return 0


if __name__ == "__main__":
    sys.exit(main())
