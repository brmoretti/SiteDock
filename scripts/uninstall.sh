#!/usr/bin/env bash
set -euo pipefail

APP_ID="org.x.webapp-manager-rs"
BIN_NAME="webapp-manager-rs"
INSTALL_ROOT="${HOME}/.local"

rm -f "${INSTALL_ROOT}/bin/${BIN_NAME}"
rm -f "${INSTALL_ROOT}/share/applications/${APP_ID}.desktop"
rm -f "${INSTALL_ROOT}/share/icons/hicolor/scalable/apps/${BIN_NAME}.svg"

echo "Uninstalled ${BIN_NAME} from ${INSTALL_ROOT}."
