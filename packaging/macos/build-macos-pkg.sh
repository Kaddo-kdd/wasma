#!/usr/bin/env bash
set -euo pipefail

# Builds macOS ARM64 native .pkg installer from an already-validated portable tarball.
# Reuses the validated wasma binary without recompiling (AN-080 §3.5).
# NOTE: Candidate packages built without Apple Developer ID credentials are unsigned;
# Gatekeeper behavior is explicitly documented in docs/installation.md.

if [ "$#" -ne 3 ]; then
  echo "Usage: $0 <portable.tar.gz> <version> <output_dir>" >&2
  exit 1
fi

PORTABLE_TARBALL="$1"
RAW_VERSION="$2"
OUTPUT_DIR="$3"

VERSION="${RAW_VERSION#v}"
VERSION="${VERSION%%-*}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORK_DIR="$(mktemp -d)"
trap 'rm -rf "${WORK_DIR}"' EXIT

if [ ! -f "${PORTABLE_TARBALL}" ]; then
  echo "ERROR: Validated portable tarball not found: ${PORTABLE_TARBALL}" >&2
  exit 1
fi

mkdir -p "${WORK_DIR}/extract" "${WORK_DIR}/root/usr/local/bin" "${WORK_DIR}/root/usr/local/share/doc/wasma" "${WORK_DIR}/resources" "${OUTPUT_DIR}"

tar -xzf "${PORTABLE_TARBALL}" -C "${WORK_DIR}/extract"

for f in wasma LICENSE README.md; do
  if [ ! -f "${WORK_DIR}/extract/${f}" ]; then
    echo "ERROR: Required validated file missing from portable tarball: ${f}" >&2
    exit 1
  fi
done

install -m 0755 "${WORK_DIR}/extract/wasma" "${WORK_DIR}/root/usr/local/bin/wasma"
install -m 0644 "${WORK_DIR}/extract/LICENSE" "${WORK_DIR}/root/usr/local/share/doc/wasma/LICENSE"
install -m 0644 "${WORK_DIR}/extract/README.md" "${WORK_DIR}/root/usr/local/share/doc/wasma/README.md"
cp "${WORK_DIR}/extract/LICENSE" "${WORK_DIR}/resources/LICENSE"

sed "s/__VERSION__/${VERSION}/g" "${SCRIPT_DIR}/distribution.xml" > "${WORK_DIR}/distribution.xml"

pkgbuild \
  --root "${WORK_DIR}/root" \
  --identifier "org.wasma.cli" \
  --version "${VERSION}" \
  --install-location "/" \
  "${WORK_DIR}/wasma-component.pkg"

OUT_PKG="${OUTPUT_DIR}/Wasma-v${VERSION}-arm64.pkg"

productbuild \
  --distribution "${WORK_DIR}/distribution.xml" \
  --package-path "${WORK_DIR}" \
  --resources "${WORK_DIR}/resources" \
  "${OUT_PKG}"

echo "macOS installer built successfully: ${OUT_PKG}"
ls -lh "${OUT_PKG}"
