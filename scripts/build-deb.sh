#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PKG_NAME="webapp-manager-rs"
ARCH="$(dpkg --print-architecture)"
VERSION="$(grep -m1 '^version' "${PROJECT_DIR}/Cargo.toml" | sed -E 's/version\s*=\s*"([^"]+)"/\1/')"
OUT_DIR="${PROJECT_DIR}/dist"
BUILD_ROOT="${PROJECT_DIR}/target/deb-build/${PKG_NAME}"

if ! command -v dpkg-deb >/dev/null 2>&1; then
  echo "dpkg-deb not found. Install dpkg-dev first: sudo apt install dpkg-dev"
  exit 1
fi

echo "==> Building release binary"
cd "${PROJECT_DIR}"
cargo build --release

rm -rf "${BUILD_ROOT}"
mkdir -p \
  "${BUILD_ROOT}/DEBIAN" \
  "${BUILD_ROOT}/usr/bin" \
  "${BUILD_ROOT}/usr/share/applications" \
  "${BUILD_ROOT}/usr/share/icons/hicolor/scalable/apps"

install -m 0755 "${PROJECT_DIR}/target/release/${PKG_NAME}" "${BUILD_ROOT}/usr/bin/${PKG_NAME}"
install -m 0644 "${PROJECT_DIR}/packaging/${PKG_NAME}.desktop" "${BUILD_ROOT}/usr/share/applications/${PKG_NAME}.desktop"

if [[ -f "${PROJECT_DIR}/resources/webapp-manager.svg" ]]; then
  install -m 0644 "${PROJECT_DIR}/resources/webapp-manager.svg" "${BUILD_ROOT}/usr/share/icons/hicolor/scalable/apps/${PKG_NAME}.svg"
fi

cat > "${BUILD_ROOT}/DEBIAN/control" <<CONTROL
Package: ${PKG_NAME}
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Maintainer: Web Apps Rust Maintainers <maintainers@example.com>
Depends: libc6 (>= 2.31), libgtk-4-1
Description: Web Apps manager based on Linux Mint Web App Manager
 GTK4 + Rust desktop app to create and manage website launchers.
CONTROL

mkdir -p "${OUT_DIR}"
DEB_PATH="${OUT_DIR}/${PKG_NAME}_${VERSION}_${ARCH}.deb"

echo "==> Building ${DEB_PATH}"
dpkg-deb --build "${BUILD_ROOT}" "${DEB_PATH}"

echo "==> Done"
echo "Install with: sudo apt install ./${DEB_PATH#${PROJECT_DIR}/}"
