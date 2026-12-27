#!/usr/bin/env bash
# Uninstalls Rustcast for the current user.
# GStreamer, PipeWire, GTK and libadwaita stay: the Ubuntu desktop needs them.
set -uo pipefail

APP_ID="io.github.pablo972.Rustcast"
BIN="$HOME/.local/bin/rustcast"
CONFIG="$HOME/.config/rustcast"
ICONS="$HOME/.local/share/icons/hicolor/scalable/apps"

ask() {
  local reply
  read -r -p "$1 [y/N] " reply
  [[ "$reply" =~ ^[yY]$ ]]
}

PORT=$(grep -o '"port": *[0-9]*' "$CONFIG/settings.json" 2>/dev/null | grep -o '[0-9]*$' || true)
PORT=${PORT:-8765}

echo "==> Stopping Rustcast if it is running"
pkill -x rustcast 2>/dev/null && echo "    Stopped." || echo "    It was not running."

echo "==> Removing files"
rm -f "$BIN"
rm -f "$ICONS/rustcast.svg"
rm -f "$HOME/.local/share/applications/$APP_ID.desktop"
gtk-update-icon-cache -q -t -f "$HOME/.local/share/icons/hicolor" 2>/dev/null || true
update-desktop-database -q "$HOME/.local/share/applications" 2>/dev/null || true

if [[ -d "$CONFIG" ]] && ask "Delete the settings and the access link ($CONFIG)?"; then
  rm -rf "$CONFIG"
fi

if command -v ufw >/dev/null && sudo ufw status 2>/dev/null | grep -q "$PORT/tcp"; then
  if ask "Close port $PORT in the firewall (ufw)?"; then
    sudo ufw delete allow "$PORT/tcp"
  fi
fi

echo
echo "Rustcast uninstalled."
echo "GStreamer, PipeWire, GTK and libadwaita were kept: the Ubuntu desktop needs them."
