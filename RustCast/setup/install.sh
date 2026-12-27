#!/usr/bin/env bash
# Installs Rustcast for the current user, from target/release/rustcast.
# Build it first with ./setup/build.sh.
set -euo pipefail
# From the root of the repository, wherever it is run from.
cd "$(dirname "$0")/.."

APP_ID="io.github.pablo972.Rustcast"
BIN="$HOME/.local/bin/rustcast"
DESKTOP="$HOME/.local/share/applications/$APP_ID.desktop"
SOURCE="target/release/rustcast"
ICONS="$HOME/.local/share/icons/hicolor/scalable/apps"
CONFIG="$HOME/.config/rustcast"

# Earlier versions, under the old name TabletScreen.
OLD_ID="io.github.pablo972.TabletScreen"
OLD_CONFIG="$HOME/.config/tabletscreen"
OLD_PYTHON="$HOME/.local/share/tabletscreen"

if [[ ! -x "$SOURCE" ]]; then
  echo "$SOURCE not found. Build it first with ./setup/build.sh" >&2
  exit 1
fi

echo "==> Installing runtime libraries (asks for your password)"
sudo apt-get update
sudo apt-get install -y gstreamer1.0-pipewire gstreamer1.0-plugins-base \
  gstreamer1.0-plugins-good libgtk-4-1 libadwaita-1-0 \
  adb   # only for the USB connection with Android tablets

if [[ -d "$OLD_PYTHON" ]]; then
  echo "==> Removing the earlier Python version"
  pkill -f "$OLD_PYTHON/tabletscreen.py" 2>/dev/null || true
  rm -rf "$OLD_PYTHON"
  rm -f "$HOME/.local/share/applications/tabletscreen.desktop"
  rm -f "$HOME/.local/bin/tabletscreen"
fi

if [[ -e "$HOME/.local/share/applications/$OLD_ID.desktop" ]]; then
  echo "==> Removing TabletScreen, the earlier name of Rustcast"
  pkill -x tabletscreen 2>/dev/null || true
  rm -f "$HOME/.local/bin/tabletscreen"
  rm -f "$HOME/.local/share/applications/$OLD_ID.desktop"
  rm -f "$ICONS/tabletscreen.svg" "$ICONS/$OLD_ID.svg"
fi

# Keeps the settings and the link of TabletScreen, so the tablets need no
# new link.
if [[ -d "$OLD_CONFIG" && ! -e "$CONFIG" ]]; then
  echo "==> Moving the settings of TabletScreen to $CONFIG"
  mv "$OLD_CONFIG" "$CONFIG"
fi

echo "==> Copying files"
rm -f "$BIN"
install -Dm755 "$SOURCE" "$BIN"
install -Dm644 src/gui/icons/rustcast.svg "$ICONS/rustcast.svg"
mkdir -p "$(dirname "$DESKTOP")"
cat > "$DESKTOP" <<DESKTOP_ENTRY
[Desktop Entry]
Name=Rustcast
Comment=Use a tablet as an extended display
Exec=$BIN
Icon=rustcast
Terminal=false
Type=Application
Categories=Utility;GTK;
Keywords=tablet;display;monitor;screen;extend;second;
StartupNotify=true
DESKTOP_ENTRY

gtk-update-icon-cache -q -t -f "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
update-desktop-database -q "$HOME/.local/share/applications" 2>/dev/null || true

if command -v ufw >/dev/null && sudo ufw status | grep -q "Status: active"; then
  PORT=$(grep -o '"port": *[0-9]*' "$CONFIG/settings.json" 2>/dev/null | grep -o '[0-9]*$' || true)
  PORT=${PORT:-8765}
  echo "==> Opening port $PORT in the firewall (ufw)"
  sudo ufw allow "$PORT/tcp"
fi

echo
echo "Done. Open Rustcast from the applications menu."
