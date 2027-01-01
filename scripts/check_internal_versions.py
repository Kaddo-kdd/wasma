#!/usr/bin/env python3
"""Verify internal Wasma crate version consistency across workspace and examples.

Fails with exit code 1 if any Cargo.toml under crates/ or examples/ declares a
`wasma-*` path dependency with a version different from `[workspace.package] version`
in the root Cargo.toml. Excludes `_reference/` (read-only historical POC) and `target/`.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent


def read_workspace_version(root_cargo: pathlib.Path) -> str:
    text = root_cargo.read_text(encoding="utf-8")
    section = re.search(
        r"\[workspace\.package\]([\s\S]*?)(?:\n\[|\Z)", text
    )
    if not section:
        raise RuntimeError("Missing [workspace.package] in root Cargo.toml")
    match = re.search(r'^\s*version\s*=\s*"([^"]+)"', section.group(1), re.M)
    if not match:
        raise RuntimeError("Missing version in [workspace.package]")
    return match.group(1)


def audit_manifests(expected_version: str) -> list[str]:
    errors: list[str] = []
    dep_pattern = re.compile(
        r'^\s*(wasma-[a-z0-9-]+)\s*=\s*\{[^}]*path\s*=\s*"[^"]+"[^}]*version\s*=\s*"([^"]+)"[^}]*\}',
        re.M,
    )
    dep_pattern_rev = re.compile(
        r'^\s*(wasma-[a-z0-9-]+)\s*=\s*\{[^}]*version\s*=\s*"([^"]+)"[^}]*path\s*=\s*"[^"]+"[^}]*\}',
        re.M,
    )

    for base in (ROOT / "crates", ROOT / "examples"):
        if not base.exists():
            continue
        for cargo in sorted(base.rglob("Cargo.toml")):
            if "target" in cargo.parts:
                continue
            rel = cargo.relative_to(ROOT).as_posix()
            text = cargo.read_text(encoding="utf-8")
            for pattern in (dep_pattern, dep_pattern_rev):
                for m in pattern.finditer(text):
                    dep_name, dep_ver = m.group(1), m.group(2)
                    if dep_ver != expected_version:
                        errors.append(
                            f"{rel}: dependency '{dep_name}' has version '{dep_ver}', expected '{expected_version}'"
                        )
    return errors


def main() -> int:
    expected = read_workspace_version(ROOT / "Cargo.toml")
    errors = audit_manifests(expected)
    if errors:
        print(
            f"Internal version consistency check FAILED (workspace version = {expected}):",
            file=sys.stderr,
        )
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1
    print(f"Internal version consistency OK (all wasma-* path deps == {expected}).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
