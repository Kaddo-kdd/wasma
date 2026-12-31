#!/bin/sh
# Official Wasma Linux installer (x86_64 GNU)
# Downloads the latest GitHub Release (.deb or .rpm), verifies its SHA-256 checksum
# against INSTALLER_SHA256SUMS, and installs /usr/bin/wasma.
#
# Usage:
#   curl -fsSL https://wasma.org/install.sh | sh
#   # Or inspect before running:
#   curl -fsSLO https://wasma.org/install.sh && sh install.sh
#   # Optional version pin:
#   WASMA_VERSION=v0.3.0 curl -fsSL https://wasma.org/install.sh | sh

set -eu

REPO="Kaddo-kdd/wasma"

fail() {
  printf 'wasma install error: %s\n' "$1" >&2
  exit 1
}

need_cmd() {
  command -v "$1" >/dev/null 2>&1 || fail "required command '$1' not found"
}

OS="$(uname -s)"
ARCH="$(uname -m)"

[ "$OS" = "Linux" ] || fail "this installer targets Linux only (detected: $OS). See https://wasma.org/download/"
case "$ARCH" in
  x86_64|amd64) ;;
  *) fail "unsupported architecture '$ARCH'. Linux x86_64 GNU is required." ;;
esac

need_cmd curl
need_cmd sha256sum

if command -v dpkg >/dev/null 2>&1; then
  PKG_FMT="deb"
elif command -v rpm >/dev/null 2>&1; then
  PKG_FMT="rpm"
else
  fail "neither 'dpkg' nor 'rpm' found. Download a package manually from https://github.com/$REPO/releases"
fi

if [ -n "${WASMA_VERSION:-}" ]; then
  TAG="$WASMA_VERSION"
else
  printf 'Fetching latest Wasma release from GitHub...\n'
  TAG="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" \
    | sed -n 's/.*"tag_name"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' \
    | head -n 1)"
  [ -n "$TAG" ] || fail "could not determine latest release tag from GitHub API"
fi

VER="${TAG#v}"
case "$PKG_FMT" in
  deb) PKG_FILE="wasma_${VER}_amd64.deb" ;;
  rpm) PKG_FILE="wasma-${VER}-1.x86_64.rpm" ;;
esac

BASE_URL="https://github.com/$REPO/releases/download/$TAG"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT INT TERM

printf 'Downloading %s (%s)...\n' "$PKG_FILE" "$TAG"
curl -fsSL "$BASE_URL/$PKG_FILE" -o "$TMP_DIR/$PKG_FILE"
curl -fsSL "$BASE_URL/INSTALLER_SHA256SUMS" -o "$TMP_DIR/INSTALLER_SHA256SUMS"

printf 'Verifying SHA-256 checksum...\n'
EXPECTED_HASH="$(awk -v f="$PKG_FILE" '$2 == f { print $1 }' "$TMP_DIR/INSTALLER_SHA256SUMS")"
[ -n "$EXPECTED_HASH" ] || fail "checksum for '$PKG_FILE' not found in INSTALLER_SHA256SUMS"
ACTUAL_HASH="$(sha256sum "$TMP_DIR/$PKG_FILE" | awk '{ print $1 }')"

if [ "$EXPECTED_HASH" != "$ACTUAL_HASH" ]; then
  fail "SHA-256 mismatch for $PKG_FILE (expected $EXPECTED_HASH, got $ACTUAL_HASH)"
fi
printf 'Checksum verified: %s\n' "$ACTUAL_HASH"

SUDO=""
if [ "$(id -u)" -ne 0 ]; then
  need_cmd sudo
  SUDO="sudo"
fi

printf 'Installing %s...\n' "$PKG_FILE"
case "$PKG_FMT" in
  deb) $SUDO dpkg -i "$TMP_DIR/$PKG_FILE" ;;
  rpm) $SUDO rpm -Uvh "$TMP_DIR/$PKG_FILE" ;;
esac

printf '\nInstalled successfully: '
wasma --version
