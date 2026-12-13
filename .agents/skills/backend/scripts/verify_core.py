#!/usr/bin/env python3
"""Zero-dependency verifier for AimRust core engine, TOML persistence, tasks, and packaging."""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]

EXPECTED_PINS = {
    "bevy": "=0.20.1",
    "bevy_egui": "=0.43.1",
    "serde": "=1.0.229",
    "toml": "=1.2.1",
    "dirs": "=7.0.0",
}


def strip_cfg_test(text: str) -> str:
    """Drop everything after the first #[cfg(test)] module marker."""
    idx = text.find("#[cfg(test)]")
    return text if idx == -1 else text[:idx]


def check_cargo_pins() -> tuple[list[str], str]:
    errors: list[str] = []
    cargo = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    ver_match = re.search(r'^version\s*=\s*"([^"]+)"', cargo, re.MULTILINE)
    version = ver_match.group(1) if ver_match else "unknown"

    for crate, pin in EXPECTED_PINS.items():
        # Match either `crate = "=x.y.z"` or `crate = { version = "=x.y.z", ... }`
        pat = rf'^{re.escape(crate)}\s*=\s*(?:"{re.escape(pin)}"|\{{[^}}]*version\s*=\s*"{re.escape(pin)}")'
        if not re.search(pat, cargo, re.MULTILINE):
            errors.append(f"Cargo.toml: `{crate}` is not pinned to `{pin}`")
    return errors, version


def check_task_registry() -> list[str]:
    errors: list[str] = []
    tasks_dir = ROOT / "src" / "tasks"
    mod_lines = [
        ln for ln in (tasks_dir / "mod.rs").read_text(encoding="utf-8").splitlines()
        if not ln.strip().startswith("//")
    ]
    mod_rs = "\n".join(mod_lines)
    m = re.search(r"^register_tasks!\s*\(([^)]*)\)", mod_rs, re.MULTILINE | re.DOTALL)
    if not m:
        return ["src/tasks/mod.rs: missing register_tasks!(...) invocation"]

    registered = {t.strip() for t in m.group(1).split(",") if t.strip()}
    on_disk = {
        p.parent.name
        for p in tasks_dir.glob("*/mod.rs")
        if p.parent.name != "_template"
    }

    for missing in sorted(on_disk - registered):
        errors.append(f"src/tasks/{missing}/mod.rs exists on disk but is missing from register_tasks!()")
    for orphan in sorted(registered - on_disk):
        errors.append(f"register_tasks!() references `{orphan}` but src/tasks/{orphan}/mod.rs does not exist")
    return errors


def check_serde_defaults() -> tuple[list[str], list[str]]:
    errors: list[str] = []
    warnings: list[str] = []
    for rel in ("src/core/config.rs", "src/core/storage.rs"):
        path = ROOT / rel
        if not path.exists():
            errors.append(f"Missing persistence module: {rel}")
            continue
        lines = strip_cfg_test(path.read_text(encoding="utf-8")).splitlines()
        for i, line in enumerate(lines):
            if "pub struct " in line:
                window = "\n".join(lines[max(0, i - 8) : i])
                if "Deserialize" in window and "serde(default" not in window:
                    struct_name = line.split("pub struct ")[1].split()[0].rstrip("{(")
                    msg = f"{rel}:{i + 1}: Deserialize struct `{struct_name}` missing #[serde(default)]"
                    if rel == "src/core/config.rs" or struct_name in ("Scores", "TaskScores"):
                        errors.append(msg)
                    else:
                        warnings.append(msg)
    return errors, warnings


def check_unwraps() -> list[str]:
    warnings: list[str] = []
    scan_dirs = [ROOT / "src" / "core", ROOT / "src" / "tasks"]
    pat = re.compile(r"\.(unwrap|expect)\s*\(")
    for base in scan_dirs:
        for path in sorted(base.rglob("*.rs")):
            rel = path.relative_to(ROOT).as_posix()
            if rel.startswith("src/core/ui/") or rel.startswith("src/tasks/_template/"):
                continue
            code = strip_cfg_test(path.read_text(encoding="utf-8"))
            for lineno, line in enumerate(code.splitlines(), 1):
                stripped = line.strip()
                if stripped.startswith("//"):
                    continue
                if pat.search(stripped):
                    warnings.append(f"{rel}:{lineno}: `{stripped[:90]}`")
    return warnings


def check_packaging_versions(cargo_version: str) -> list[str]:
    warnings: list[str] = []
    desktop = ROOT / "packaging" / "io.github.michaelx17.AimRust.desktop"
    if desktop.exists():
        txt = desktop.read_text(encoding="utf-8")
        m = re.search(r"^X-AppImage-Version=(.+)$", txt, re.MULTILINE)
        if m and m.group(1).strip() != cargo_version:
            warnings.append(f"packaging/.desktop version `{m.group(1).strip()}` != Cargo.toml `{cargo_version}`")

    metainfo = ROOT / "packaging" / "io.github.michaelx17.AimRust.metainfo.xml"
    if metainfo.exists():
        txt = metainfo.read_text(encoding="utf-8")
        m = re.search(r'<release\s+version="([^"]+)"', txt)
        if m and m.group(1).strip() != cargo_version:
            warnings.append(f"packaging/.metainfo.xml latest release `{m.group(1).strip()}` != Cargo.toml `{cargo_version}`")

    hub = ROOT / "packaging" / ".appimage-hub.json"
    if hub.exists():
        data = json.loads(hub.read_text(encoding="utf-8"))
        hub_ver = str(data.get("version", ""))
        if hub_ver and hub_ver != cargo_version:
            warnings.append(f"packaging/.appimage-hub.json version `{hub_ver}` != Cargo.toml `{cargo_version}`")
    return warnings


def main() -> int:
    parser = argparse.ArgumentParser(description="Verify AimRust core, persistence, tasks, and packaging invariants.")
    parser.add_argument("--strict", action="store_true", help="Fail on warnings (packaging drift, non-test unwrap/expect).")
    args = parser.parse_args()

    errors: list[str] = []
    warnings: list[str] = []

    pin_errs, cargo_ver = check_cargo_pins()
    errors.extend(pin_errs)
    errors.extend(check_task_registry())
    serde_errs, serde_warns = check_serde_defaults()
    errors.extend(serde_errs)

    unwrap_warns = check_unwraps()
    pkg_warns = check_packaging_versions(cargo_ver)
    warnings.extend(pkg_warns)
    warnings.extend(serde_warns)

    print(f"[backend] Cargo.toml version: {cargo_ver}")
    if errors:
        print(f"[backend] FAIL ({len(errors)} error(s)):")
        for e in errors:
            print(f"  ERROR: {e}")
    else:
        print("[backend] Core pins, task registry, and serde(default) checks: PASS")

    if pkg_warns:
        print(f"[backend] Packaging drift ({len(pkg_warns)} warning(s)):")
        for w in pkg_warns:
            print(f"  WARN:  {w}")

    if unwrap_warns:
        print(f"[backend] Non-test .unwrap()/.expect() hits in core/tasks: {len(unwrap_warns)}")
        for w in unwrap_warns[:15]:
            print(f"  INFO:  {w}")
        if len(unwrap_warns) > 15:
            print(f"  ... and {len(unwrap_warns) - 15} more")

    if errors or (args.strict and (warnings or unwrap_warns)):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
