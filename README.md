# CrossXfer

Ultra-lightweight, high-speed **pure-Rust** file transfer app for **Apple Silicon MacBooks (M1/M2/M3/M4+)** with:

- **Android USB Transfer**: Pure-Rust async MTP via [`mtp-rs`](https://github.com/vdavid/mtp-rs) over native macOS IOKit (no `libmtp`, no `libusb`, no USB Debugging required), plus automatic **ADB Turbo mode** when `adb` and USB Debugging are available.
- **iPhone / iPad USB Transfer**: Pure-Rust Apple File Conduit (AFC) via [`idevice`](https://github.com/jkcoxson/idevice) over macOS `usbmuxd` (no C `libimobiledevice` required).
- **Router-Free Wi-Fi Hotspot Transfer**: Works over iPhone Personal Hotspot, Android Wi-Fi Hotspot / USB Tethering, Windows Mobile Hotspot, or Mac Internet Sharing (`bridge100`) — scan the inline SVG QR code from any **Android, iPhone, Windows, or Mac** browser with zero app install on the peer device.
- **Consistent & Verified**: 256 KiB streaming buffers, atomic `.crossxfer.part` writes, resumable chunked uploads, HTTP `Range` (`206 Partial Content`) downloads, real-time SHA-256 verification, path-traversal protection, and 6-digit PIN / QR token pairing.
- **Tiny Footprint**: Native `arm64` stripped Rust binary + ~70 KB native `WKWebView` macOS app wrapper (`CrossXfer.app`) — zero Electron/Chromium bloat.

## Quick Start

### Launch the macOS App (M1+ Apple Silicon)
```bash
open dist/CrossXfer.app
```

### Rebuild & Package
```bash
./scripts/package_macos_app.sh
```

### CLI Commands (Mac ↔ Mac / Mac ↔ Windows)
```bash
# Start server & print QR/PIN pairing info
crossxfer serve --port 47830 --dir ~/Downloads/CrossXfer

# Send a file with end-to-end SHA-256 verification
crossxfer send http://192.168.2.1:47830 ./video.mp4 --token 123456

# Receive a file atomically
crossxfer receive http://192.168.2.1:47830 video.mp4 ./video.mp4 --token 123456

# Auto-discover nearby peers over hotspot (UDP 47831)
crossxfer discover

# List connected Android (MTP/ADB) and iPhone (usbmuxd/AFC) USB devices
crossxfer usb

# Run built-in atomic streaming + SHA-256 benchmark
crossxfer bench --mb 128
```

## Notes
- **Android USB (MTP)**: Unlock the phone and set USB mode to **File Transfer**. Close competing MTP apps (Android File Transfer / OpenMTP).
- **iPhone USB (AFC)**: Unlock the iPhone and tap **Trust This Computer**.
- **Hotspot without Wi-Fi Router**: Turn on Personal Hotspot on iPhone/Android (or enable *Internet Sharing* in macOS System Settings via the **Open Mac Hotspot Settings** button in the app).

## Tests
```bash
cargo test
```
