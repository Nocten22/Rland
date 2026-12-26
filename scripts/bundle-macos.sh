#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT_DIR"

echo "==> Building Pure Rust release binary..."
cargo build --release

APP_DIR="$ROOT_DIR/target/release/bundle/RustIsland.app"
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$ROOT_DIR/target/release/rust-island" "$APP_DIR/Contents/MacOS/rust-island"
cp "$ROOT_DIR/assets/Info.plist" "$APP_DIR/Contents/Info.plist"
cp "$ROOT_DIR/assets/icon.icns" "$APP_DIR/Contents/Resources/icon.icns"

echo "==> Bundled: $APP_DIR"
du -sh "$APP_DIR"

if [[ "${1:-}" == "--install" ]]; then
  pkill -x rust-island 2>/dev/null || true
  rm -rf /Applications/RustIsland.app
  cp -R "$APP_DIR" /Applications/RustIsland.app
  echo "==> Installed to /Applications/RustIsland.app"
  open /Applications/RustIsland.app
fi
