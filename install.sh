#!/usr/bin/env bash
# Build and install warp-tray for the current user. Run from the project folder.
# The icons (icons/*.svg) are rendered and embedded into the binary at build time,
# so there is nothing to install for them: edit an SVG, re-run this script.
set -euo pipefail
cd "$(dirname "$0")"

BIN_DIR="$HOME/.local/bin"
AUTOSTART_DIR="$HOME/.config/autostart"

for state in connected disconnected; do
    [ -f "icons/warp-tray-$state.svg" ] || { echo "missing icons/warp-tray-$state.svg" >&2; exit 1; }
done

cargo build --release

# Stop a running copy first (it would otherwise be replaced while in use).
pkill -x warp-tray 2>/dev/null || true
install -Dm755 target/release/warp-tray "$BIN_DIR/warp-tray"

# The autostart Exec line needs an absolute path (no ~ or $HOME expansion there).
mkdir -p "$AUTOSTART_DIR"
sed "s|@BIN@|$BIN_DIR/warp-tray|" warp-tray.desktop > "$AUTOSTART_DIR/warp-tray.desktop"

echo "Installed: $BIN_DIR/warp-tray"
echo "Autostart: $AUTOSTART_DIR/warp-tray.desktop"
echo
echo "Start it now with:  nohup $BIN_DIR/warp-tray >/dev/null 2>&1 &"
