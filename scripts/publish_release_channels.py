#!/usr/bin/env python3
"""Atomically verify a published GitHub Release and sync Scoop Bucket + Homebrew Tap.

Fail-closed guarantee:
1. Verifies that GitHub Release `v<VERSION>` exists and that both the Windows `.msi`
   and macOS `.pkg` installers + `INSTALLER_SHA256SUMS` return HTTP 200.
2. Reads the authoritative SHA-256 hashes from `INSTALLER_SHA256SUMS` on the live release.
3. Only after HTTP 200 is confirmed, updates `Kaddo-kdd/scoop-bucket` (`bucket/wasma.json`)
   and `Kaddo-kdd/homebrew-tap` (`Casks/wasma.rb`) via `gh api`.

This eliminates 404 races where Scoop/Homebrew advertises a version before its
GitHub Release assets are uploaded and reachable.
"""

from __future__ import annotations

import base64
import json
import subprocess
import sys
import urllib.request

REPO = "Kaddo-kdd/wasma"


def http_head_ok(url: str) -> int:
    req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": "wasma-release-sync"})
    with urllib.request.urlopen(req, timeout=20) as resp:
        return resp.status


def http_get_text(url: str) -> str:
    req = urllib.request.Request(url, headers={"User-Agent": "wasma-release-sync"})
    with urllib.request.urlopen(req, timeout=20) as resp:
        return resp.read().decode("utf-8")


def parse_checksums(text: str) -> dict[str, str]:
    out: dict[str, str] = {}
    for line in text.splitlines():
        parts = line.strip().split()
        if len(parts) >= 2:
            out[parts[1].lstrip("*")] = parts[0].lower()
    return out


def gh_api_json(args: list[str]) -> dict:
    res = subprocess.run(["gh", "api", *args], check=True, capture_output=True, text=True)
    return json.loads(res.stdout)


def update_github_file(repo: str, path: str, content: str, message: str) -> str:
    meta = gh_api_json([f"repos/{repo}/contents/{path}"])
    sha = meta["sha"]
    b64 = base64.b64encode(content.encode("utf-8")).decode("ascii")
    out = gh_api_json([
        "-X",
        "PUT",
        f"repos/{repo}/contents/{path}",
        "-f",
        f"message={message}",
        "-f",
        f"content={b64}",
        "-f",
        f"sha={sha}",
    ])
    return out["commit"]["sha"]


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: python scripts/publish_release_channels.py <version>  (e.g. 0.5.0)", file=sys.stderr)
        return 2

    ver = sys.argv[1].lstrip("v")
    tag = f"v{ver}"
    base = f"https://github.com/{REPO}/releases/download/{tag}"

    msi_name = f"Wasma-{tag}-x64.msi"
    pkg_name = f"Wasma-{tag}-arm64.pkg"
    sums_url = f"{base}/INSTALLER_SHA256SUMS"
    msi_url = f"{base}/{msi_name}"
    pkg_url = f"{base}/{pkg_name}"

    # 1. Fail-closed HTTP 200 verification on live GitHub Release assets
    for label, url in [("INSTALLER_SHA256SUMS", sums_url), (msi_name, msi_url), (pkg_name, pkg_url)]:
        status = http_head_ok(url)
        if status != 200:
            print(f"ERROR: {label} returned HTTP {status} at {url}; aborting channel sync.", file=sys.stderr)
            return 1
        print(f"OK HTTP 200: {url}")

    # 2. Parse authoritative SHA-256 hashes from live release
    checksums = parse_checksums(http_get_text(sums_url))
    msi_sha = checksums.get(msi_name)
    pkg_sha = checksums.get(pkg_name)
    if not msi_sha or not pkg_sha:
        print(f"ERROR: Missing expected hashes in INSTALLER_SHA256SUMS: {checksums}", file=sys.stderr)
        return 1

    # 3. Build Scoop and Homebrew manifests
    scoop_manifest = json.dumps(
        {
            "version": ver,
            "description": "Verifiable WebAssembly component toolchain and independent runtime CLI",
            "homepage": "https://wasma.org",
            "license": "MIT",
            "architecture": {
                "64bit": {
                    "url": msi_url,
                    "hash": msi_sha,
                }
            },
            "extract_dir": "LocalApp\\Programs\\Wasma",
            "bin": "bin\\wasma.exe",
            "checkver": {"github": f"https://github.com/{REPO}"},
            "autoupdate": {
                "architecture": {
                    "64bit": {
                        "url": f"https://github.com/{REPO}/releases/download/v$version/Wasma-v$version-x64.msi"
                    }
                }
            },
        },
        indent=2,
    ) + "\n"

    homebrew_cask = f'''# Homebrew Cask for Wasma {tag} (macOS Apple Silicon ARM64).
# Target tap repository: Kaddo-kdd/homebrew-tap
# Install command once tap is created: brew install --cask kaddo-kdd/tap/wasma
# Consumes the official prebuilt .pkg installer from GitHub Releases.

cask "wasma" do
  arch arm: "arm64"

  version "{ver}"
  sha256 "{pkg_sha}"

  url "https://github.com/{REPO}/releases/download/v#{{version}}/Wasma-v#{{version}}-#{{arch}}.pkg"
  name "Wasma"
  desc "Verifiable WebAssembly component toolchain and independent runtime CLI"
  homepage "https://wasma.org"

  depends_on arch: :arm64

  pkg "Wasma-v#{{version}}-#{{arch}}.pkg"

  uninstall pkgutil: "org.wasma.cli",
            delete:  "/usr/local/bin/wasma"
end
'''

    scoop_sha = update_github_file(
        "Kaddo-kdd/scoop-bucket",
        "bucket/wasma.json",
        scoop_manifest,
        f"chore: bump wasma manifest to {tag} (HTTP 200 verified)",
    )
    hb_sha = update_github_file(
        "Kaddo-kdd/homebrew-tap",
        "Casks/wasma.rb",
        homebrew_cask,
        f"chore: bump wasma cask to {tag} (HTTP 200 verified)",
    )
    print(f"Synced Kaddo-kdd/scoop-bucket ({scoop_sha[:7]}) and Kaddo-kdd/homebrew-tap ({hb_sha[:7]}) to {tag}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
