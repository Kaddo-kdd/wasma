#!/usr/bin/env bash
set -euo pipefail

# Builds Linux x86_64 native .deb and .rpm packages from an already-validated portable tarball.
# Reuses the validated wasma binary without recompiling (AN-080 §3.5).
# Avoids maintainer scripts (postinst/postrm) to keep system state clean (AN-080 §3.3).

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

mkdir -p "${WORK_DIR}/extract" "${OUTPUT_DIR}"
tar -xzf "${PORTABLE_TARBALL}" -C "${WORK_DIR}/extract"

for f in wasma LICENSE README.md; do
  if [ ! -f "${WORK_DIR}/extract/${f}" ]; then
    echo "ERROR: Required validated file missing from portable tarball: ${f}" >&2
    exit 1
  fi
done

# 1. Build Debian package (.deb) using native dpkg-deb
DEB_ROOT="${WORK_DIR}/deb-root"
mkdir -p "${DEB_ROOT}/DEBIAN" "${DEB_ROOT}/usr/bin" "${DEB_ROOT}/usr/share/doc/wasma"

install -m 0755 "${WORK_DIR}/extract/wasma" "${DEB_ROOT}/usr/bin/wasma"
install -m 0644 "${WORK_DIR}/extract/LICENSE" "${DEB_ROOT}/usr/share/doc/wasma/LICENSE"
install -m 0644 "${WORK_DIR}/extract/README.md" "${DEB_ROOT}/usr/share/doc/wasma/README.md"

INSTALLED_SIZE="$(du -sk "${DEB_ROOT}/usr" | cut -f1)"

cat > "${DEB_ROOT}/DEBIAN/control" <<EOF
Package: wasma
Version: ${VERSION}
Section: devel
Priority: optional
Architecture: amd64
Installed-Size: ${INSTALLED_SIZE}
Depends: libc6 (>= 2.31)
Maintainer: Kaddo <maintainers@wasma.org>
Homepage: https://wasma.org
Description: Wasma CLI — WebAssembly agent-native runtime and toolchain
 Standalone CLI for compiling, verifying, testing, running and publishing
 verifiable WebAssembly components without requiring Rust or an LLM at runtime.
EOF
chmod 0644 "${DEB_ROOT}/DEBIAN/control"

OUT_DEB="${OUTPUT_DIR}/wasma_${VERSION}_amd64.deb"
dpkg-deb --root-owner-group --build "${DEB_ROOT}" "${OUT_DEB}"

# 2. Build RPM package (.rpm) using native rpmbuild
RPM_TOPDIR="${WORK_DIR}/rpmbuild"
mkdir -p "${RPM_TOPDIR}"/{BUILD,RPMS,SOURCES,SPECS,SRPMS}

rpmbuild -bb \
  --define "_topdir ${RPM_TOPDIR}" \
  --define "_wasma_version ${VERSION}" \
  --define "_wasma_staging ${WORK_DIR}/extract" \
  --target x86_64 \
  "${SCRIPT_DIR}/wasma.spec"

BUILT_RPM="${RPM_TOPDIR}/RPMS/x86_64/wasma-${VERSION}-1.x86_64.rpm"
OUT_RPM="${OUTPUT_DIR}/wasma-${VERSION}-1.x86_64.rpm"
cp "${BUILT_RPM}" "${OUT_RPM}"

echo "Linux native packages built successfully:"
ls -lh "${OUT_DEB}" "${OUT_RPM}"
