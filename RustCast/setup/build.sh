#!/usr/bin/env bash
# Builds Rustcast with the Rust and the libraries of this computer. The
# binary is left where cargo puts it, in target/release/rustcast. Install
# it after with ./setup/install.sh.
#
# The first run installs what is missing: the development libraries with apt
# (asks for your password) and Rust with rustup. Later runs only compile what
# changed, so they take seconds.
#
#   ./setup/build.sh            release build, in target/release/
#   ./setup/build.sh --debug    faster build, in target/debug/
#   ./setup/build.sh --check    tests and clippy, without building the binary
set -euo pipefail
# From the root of the repository, wherever it is run from.
cd "$(dirname "$0")/.."

# Edition 2024 needs Rust 1.85 or newer.
RUST_MIN="1.85"

PACKAGES=(
  build-essential
  pkg-config
  libgtk-4-dev
  libadwaita-1-dev
  libgstreamer1.0-dev
  libgstreamer-plugins-base1.0-dev
)


install_libraries() {
  local missing=()
  for package in "${PACKAGES[@]}"; do
    dpkg-query -W -f='${Status}' "$package" 2>/dev/null | grep -q "ok installed" \
      || missing+=("$package")
  done

  if (( ${#missing[@]} > 0 )); then
    echo "==> Installing the build libraries (asks for your password)"
    echo "    ${missing[*]}"
    sudo apt-get update
    sudo apt-get install -y "${missing[@]}"
  fi
}

install_rust() {
  # rustup installs to ~/.cargo/bin, which may not be in PATH yet.
  if ! command -v cargo >/dev/null && [[ -f "$HOME/.cargo/env" ]]; then
    source "$HOME/.cargo/env"
  fi

  if ! command -v cargo >/dev/null; then
    echo "==> Installing Rust with rustup"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
    source "$HOME/.cargo/env"
  fi

  local version
  version=$(rustc --version | awk '{print $2}')
  if [[ "$(printf '%s\n' "$RUST_MIN" "$version" | sort -V | head -n1)" != "$RUST_MIN" ]]; then
    echo "Rust $version is too old: Rustcast needs $RUST_MIN or newer." >&2
    echo "Update it with: rustup update stable" >&2
    exit 1
  fi
}


MODE="${1:-release}"
case "$MODE" in
  release | --debug | --check) ;;
  *)
    echo "Usage: ./setup/build.sh [--debug | --check]" >&2
    exit 1
    ;;
esac

install_libraries
install_rust

case "$MODE" in
  release)
    echo "==> Building (release)"
    cargo build --release
    binary=target/release/rustcast
    ;;
  --debug)
    echo "==> Building (debug)"
    cargo build
    binary=target/debug/rustcast
    ;;
  --check)
    echo "==> Tests"
    cargo test
    if cargo clippy --version >/dev/null 2>&1; then
      echo "==> Clippy"
      cargo clippy --all-targets -- -D warnings
    else
      echo "Clippy is not installed, skipped. Add it with: rustup component add clippy"
    fi
    exit 0
    ;;
esac

echo
echo "Built: $binary"
echo "Install it with: ./setup/install.sh"
