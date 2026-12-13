#!/usr/bin/env python3
"""Zero-dependency low-token triage runner for AimRust (cargo check, clippy, test, TOML validation)."""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]


def run_short(cmd: list[str], label: str) -> int:
    proc = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
    if proc.returncode == 0:
        print(f"[debug] {label}: PASS")
        return 0

    combined = (proc.stdout + "\n" + proc.stderr).splitlines()
    error_lines = [ln for ln in combined if ": error" in ln or ln.startswith("error[") or ln.startswith("error:")]
    print(f"[debug] {label}: FAIL (exit {proc.returncode})")
    if error_lines:
        print("  First error (fix this one first per single-error loop):")
        print(f"    {error_lines[0]}")
        if len(error_lines) > 1:
            print(f"  (+ {len(error_lines) - 1} more error line(s) suppressed; re-run after fixing the first)")
    else:
        for ln in combined[-10:]:
            print(f"    {ln}")
    return proc.returncode


def check_toml_file(path_str: str) -> int:
    path = Path(path_str).expanduser()
    if not path.exists():
        print(f"[debug] TOML check: FAIL (file not found: {path})")
        return 1
    try:
        import tomllib  # Python 3.11+
    except ImportError:
        print("[debug] TOML check: SKIP (requires Python 3.11+ stdlib tomllib)")
        return 0
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
        print(f"[debug] TOML check ({path.name}): PASS ({len(data)} top-level key(s))")
        return 0
    except Exception as exc:
        print(f"[debug] TOML check ({path.name}): FAIL — {exc}")
        return 1


def main() -> int:
    parser = argparse.ArgumentParser(description="Low-token triage for AimRust.")
    parser.add_argument("--clippy", action="store_true", help="Run cargo clippy --all-targets -- -D warnings.")
    parser.add_argument("--test", action="store_true", help="Run cargo test --quiet.")
    parser.add_argument("--check-toml", metavar="PATH", help="Validate a settings.toml or scores.toml file.")
    args = parser.parse_args()

    if args.check_toml:
        rc = check_toml_file(args.check_toml)
        if rc != 0:
            return rc

    rc = run_short(["cargo", "check", "--message-format=short"], "cargo check")
    if rc != 0:
        return rc

    if args.clippy:
        rc = run_short(
            ["cargo", "clippy", "--all-targets", "--message-format=short", "--", "-D", "warnings"],
            "cargo clippy",
        )
        if rc != 0:
            return rc

    if args.test:
        rc = run_short(["cargo", "test", "--quiet"], "cargo test")
        if rc != 0:
            return rc

    return 0


if __name__ == "__main__":
    sys.exit(main())
