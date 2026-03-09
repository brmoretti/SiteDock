#!/usr/bin/env bash
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_ID="org.x.webapp-manager-rs"
BIN_NAME="webapp-manager-rs"
INSTALL_ROOT="${HOME}/.local"
BIN_DIR="${INSTALL_ROOT}/bin"
APP_DIR="${INSTALL_ROOT}/share/applications"
ICON_DIR="${INSTALL_ROOT}/share/icons/hicolor/scalable/apps"

echo "==> Building release binary"
cd "${PROJECT_DIR}"
cargo build --release

mkdir -p "${BIN_DIR}" "${APP_DIR}" "${ICON_DIR}"

echo "==> Installing binary to ${BIN_DIR}/${BIN_NAME}"
install -m 0755 "${PROJECT_DIR}/target/release/${BIN_NAME}" "${BIN_DIR}/${BIN_NAME}"

if [[ -f "${PROJECT_DIR}/resources/webapp-manager.svg" ]]; then
  install -m 0644 "${PROJECT_DIR}/resources/webapp-manager.svg" "${ICON_DIR}/${BIN_NAME}.svg"
  ICON_VALUE="${BIN_NAME}"
else
  ICON_VALUE="web-browser"
fi

DESKTOP_FILE="${APP_DIR}/${APP_ID}.desktop"
cat > "${DESKTOP_FILE}" <<DESKTOP
[Desktop Entry]
Name=Web Apps (Rust)
Comment=Manage websites as desktop apps
Exec=${BIN_DIR}/${BIN_NAME}
Icon=${ICON_VALUE}
Terminal=false
Type=Application
Categories=Network;Utility;
StartupNotify=true
DESKTOP

chmod 0644 "${DESKTOP_FILE}"

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "${APP_DIR}" || true
fi

echo "==> Installation complete"
echo "Run from menu: Web Apps (Rust)"
