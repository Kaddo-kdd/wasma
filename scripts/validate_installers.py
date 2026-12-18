#!/usr/bin/env python3
"""Strict inventory, SHA-256 manifest, provenance and negative tamper validator
for Wasma native installers (AN-080).

Keeps installer validation strictly segregated from the 3-archive portable
inventory validated by AN-070.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
from pathlib import Path
from typing import Dict, List


def normalize_version(raw: str) -> str:
    clean = raw.lstrip("v")
    return clean.split("-", 1)[0]


def expected_installer_names(version: str) -> List[str]:
    v = normalize_version(version)
    return sorted([
        f"Wasma-v{v}-x64.msi",
        f"WasmaSetup-v{v}-x64.exe",
        f"Wasma-v{v}-arm64.pkg",
        f"wasma_{v}_amd64.deb",
        f"wasma-{v}-1.x86_64.rpm",
    ])


def sha256_file(path: Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def validate_inventory(installer_dir: Path, version: str) -> Dict[str, str]:
    expected = expected_installer_names(version)
    actual_files = sorted(
        p.name
        for p in installer_dir.iterdir()
        if p.is_file()
        and p.name
        not in {
            "INSTALLER_SHA256SUMS",
            "INSTALLER_SHA256SUMS.minisig",
            "INSTALLER_MANIFEST.json",
            "validation-public.pub",
        }
    )

    if actual_files != expected:
        missing = sorted(set(expected) - set(actual_files))
        extra = sorted(set(actual_files) - set(expected))
        raise ValueError(
            f"Strict installer inventory mismatch. Missing={missing}, Extra={extra}"
        )

    checksums: Dict[str, str] = {}
    for name in expected:
        p = installer_dir / name
        if p.stat().st_size == 0:
            raise ValueError(f"Installer artifact is empty (0 bytes): {name}")
        checksums[name] = sha256_file(p)
    return checksums


def write_outputs(
    installer_dir: Path,
    version: str,
    commit: str,
    source_bundle_sha256: str,
    checksums: Dict[str, str],
) -> None:
    sums_lines = [f"{digest}  {name}" for name, digest in sorted(checksums.items())]
    (installer_dir / "INSTALLER_SHA256SUMS").write_text(
        "\n".join(sums_lines) + "\n", encoding="utf-8"
    )

    manifest = {
        "schema_version": "1",
        "version": normalize_version(version),
        "raw_version": version,
        "git_commit": commit,
        "source_portable_sha256sums_digest": source_bundle_sha256,
        "artifacts": [
            {
                "filename": name,
                "sha256": digest,
                "size_bytes": (installer_dir / name).stat().st_size,
            }
            for name, digest in sorted(checksums.items())
        ],
    }
    (installer_dir / "INSTALLER_MANIFEST.json").write_text(
        json.dumps(manifest, indent=2) + "\n", encoding="utf-8"
    )


def verify_checksums(installer_dir: Path) -> None:
    sums_path = installer_dir / "INSTALLER_SHA256SUMS"
    if not sums_path.is_file():
        raise ValueError(f"Missing {sums_path}")
    for line in sums_path.read_text(encoding="utf-8").splitlines():
        if not line.strip():
            continue
        expected_hash, name = line.split("  ", 1)
        target = installer_dir / name
        if not target.is_file():
            raise ValueError(f"Referenced installer missing: {name}")
        actual_hash = sha256_file(target)
        if actual_hash != expected_hash:
            raise ValueError(
                f"SHA-256 tamper/corruption detected for {name}: "
                f"expected {expected_hash}, got {actual_hash}"
            )


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate Wasma native installers.")
    parser.add_argument("--dir", required=True, type=Path, help="Installer bundle dir")
    parser.add_argument("--version", required=True, help="Release version (e.g. v0.1.0)")
    parser.add_argument("--commit", default="unknown", help="Git commit SHA")
    parser.add_argument(
        "--source-sums-sha256",
        default="unknown",
        help="SHA-256 of the source portable SHA256SUMS file",
    )
    parser.add_argument(
        "--verify-only",
        action="store_true",
        help="Verify existing INSTALLER_SHA256SUMS against files on disk",
    )
    args = parser.parse_args()

    try:
        if args.verify_only:
            validate_inventory(args.dir, args.version)
            verify_checksums(args.dir)
            print("Installer inventory and SHA-256 verification PASSED.")
        else:
            checksums = validate_inventory(args.dir, args.version)
            write_outputs(
                args.dir,
                args.version,
                args.commit,
                args.source_sums_sha256,
                checksums,
            )
            verify_checksums(args.dir)
            print(f"Validated {len(checksums)} installers and generated manifests.")
        return 0
    except ValueError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
