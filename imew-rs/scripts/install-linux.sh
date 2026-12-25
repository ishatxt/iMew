#!/usr/bin/env bash
set -euo pipefail

# Installer for Comnyang / iMew (native Rust) on Linux Mint 27 / 22.x (Cinnamon),
# Ubuntu, and Debian-based distributions.
#
# Usage:
#   ./scripts/install-linux.sh            # installs to ~/.local/bin/imew
#   ./scripts/install-linux.sh --system   # installs to /usr/local/bin/imew

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"
SYSTEM_INSTALL=false

if [[ "${1:-}" == "--system" ]]; then
  SYSTEM_INSTALL=true
fi

echo "[1/4] Installing required Linux build dependencies via apt..."
if command -v apt-get >/dev/null 2>&1; then
  sudo apt-get update
  sudo apt-get install -y \
    build-essential \
    pkg-config \
    libasound2-dev \
    libx11-dev \
    libxi-dev \
    libxtst-dev \
    libxkbcommon-dev \
    libwayland-dev \
    libdbus-1-dev \
    libgl1-mesa-dev
else
  echo "Warning: apt-get not found; ensure build-essential, pkg-config, ALSA, X11/Xi/Xtst, xkbcommon, Wayland, D-Bus, and GL dev headers are installed."
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Error: cargo/rustc not found. Install Rust with:"
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi

echo "[2/4] Building imew release binary..."
(cd "${PROJECT_DIR}" && cargo build --release)

BIN_SRC="${PROJECT_DIR}/target/release/imew"
if [[ ! -f "${BIN_SRC}" ]]; then
  echo "Error: compiled binary not found at ${BIN_SRC}"
  exit 1
fi

if [[ "${SYSTEM_INSTALL}" == true ]]; then
  INSTALL_DIR="/usr/local/bin"
  DESKTOP_DIR="/usr/share/applications"
  ICON_DIR="/usr/share/icons/hicolor/256x256/apps"
  echo "[3/4] Installing binary to ${INSTALL_DIR}/imew (sudo)..."
  sudo install -Dm755 "${BIN_SRC}" "${INSTALL_DIR}/imew"
  sudo install -Dm644 "${PROJECT_DIR}/assets/comnyang-logo.png" "${ICON_DIR}/imew.png"
  BIN_DEST="${INSTALL_DIR}/imew"
else
  INSTALL_DIR="${HOME}/.local/bin"
  DESKTOP_DIR="${HOME}/.local/share/applications"
  ICON_DIR="${HOME}/.local/share/icons/hicolor/256x256/apps"
  echo "[3/4] Installing binary to ${INSTALL_DIR}/imew..."
  install -Dm755 "${BIN_SRC}" "${INSTALL_DIR}/imew"
  install -Dm644 "${PROJECT_DIR}/assets/comnyang-logo.png" "${ICON_DIR}/imew.png"
  BIN_DEST="${INSTALL_DIR}/imew"
fi

echo "[4/4] Creating desktop launcher entry..."
mkdir -p "${DESKTOP_DIR}"
DESKTOP_CONTENT="[Desktop Entry]
Type=Application
Name=Comnyang (iMew)
Comment=Native Rust pixel cat desktop companion
Exec=${BIN_DEST}
Icon=imew
Terminal=false
Categories=Utility;Amusement;
StartupWMClass=Comnyang
Actions=XWayland;InstallHooks;

[Desktop Action XWayland]
Name=Launch via XWayland (X11 positioning & hooks)
Exec=env WINIT_UNIX_BACKEND=x11 ${BIN_DEST}

[Desktop Action InstallHooks]
Name=Install AI Agent Hooks
Exec=${BIN_DEST} install-hooks
"

if [[ "${SYSTEM_INSTALL}" == true ]]; then
  printf "%s" "${DESKTOP_CONTENT}" | sudo tee "${DESKTOP_DIR}/imew.desktop" >/dev/null
else
  printf "%s" "${DESKTOP_CONTENT}" > "${DESKTOP_DIR}/imew.desktop"
fi

echo ""
echo "Installation complete!"
echo "  Binary:   ${BIN_DEST}"
echo "  Desktop:  ${DESKTOP_DIR}/imew.desktop"
echo "  Config:   \${XDG_CONFIG_HOME:-\$HOME/.config}/imew"
echo ""
echo "Next steps:"
echo "  1. Wire AI agent hooks (Claude Code, Cursor, Antigravity):"
echo "       ${BIN_DEST} install-hooks"
echo "  2. Verify installed hooks:"
echo "       ${BIN_DEST} check-hooks"
echo "  3. Optional video/GIF clip recording support:"
echo "       sudo apt-get install -y ffmpeg"
echo "  4. Run Comnyang:"
echo "       ${BIN_DEST}"
echo "     (On Wayland, for full desktop positioning, click-through, and global hooks:)"
echo "       WINIT_UNIX_BACKEND=x11 ${BIN_DEST}"
