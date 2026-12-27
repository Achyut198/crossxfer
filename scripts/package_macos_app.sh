#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="$ROOT/dist/CrossXfer.app"
BIN="$ROOT/target/release/crossxfer"

echo "==> Building stripped Apple Silicon (aarch64-apple-darwin) release binary..."
cargo build --release --manifest-path "$ROOT/Cargo.toml"

echo "==> Assembling lightweight CrossXfer.app bundle..."
rm -rf "$APP_DIR"
mkdir -p "$APP_DIR/Contents/MacOS" "$APP_DIR/Contents/Resources"

cp "$BIN" "$APP_DIR/Contents/Resources/crossxfer"
chmod +x "$APP_DIR/Contents/Resources/crossxfer"

echo "==> Compiling tiny native WKWebView host (arm64, zero Electron)..."
clang -arch arm64 -mmacosx-version-min=11.0 -Os \
    -fobjc-arc -framework Cocoa -framework WebKit \
    "$ROOT/macos/CrossXferHost.m" \
    -o "$APP_DIR/Contents/MacOS/CrossXfer"
strip "$APP_DIR/Contents/MacOS/CrossXfer"

cat > "$APP_DIR/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>CrossXfer</string>
  <key>CFBundleDisplayName</key>
  <string>CrossXfer</string>
  <key>CFBundleIdentifier</key>
  <string>com.crossxfer.app</string>
  <key>CFBundleVersion</key>
  <string>0.1.0</string>
  <key>CFBundleShortVersionString</key>
  <string>0.1.0</string>
  <key>CFBundleExecutable</key>
  <string>CrossXfer</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>LSArchitecturePriority</key>
  <array>
    <string>arm64</string>
  </array>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>NSLocalNetworkUsageDescription</key>
  <string>CrossXfer discovers nearby devices and transfers files directly over Wi-Fi hotspots without external routers.</string>
  <key>NSAppTransportSecurity</key>
  <dict>
    <key>NSAllowsLocalNetworking</key>
    <true/>
  </dict>
</dict>
</plist>
PLIST

echo "==> Ad-hoc signing CrossXfer.app for local Apple Silicon execution..."
codesign --force --deep --sign - "$APP_DIR"

echo ""
echo "==> Done! Bundle size:"
du -sh "$APP_DIR" "$APP_DIR/Contents/MacOS/CrossXfer" "$APP_DIR/Contents/Resources/crossxfer"
