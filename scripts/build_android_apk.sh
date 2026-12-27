#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SDK="/opt/homebrew/share/android-commandlinetools"
NDK="$SDK/ndk/27.0.12077973"
TOOLCHAIN="$NDK/toolchains/llvm/prebuilt/darwin-x86_64/bin"
BUILD_TOOLS="$SDK/build-tools/35.0.0"
PLATFORM_JAR="$SDK/platforms/android-34/android.jar"
JAVA_HOME="/opt/homebrew/opt/openjdk@17"
export PATH="$JAVA_HOME/bin:$PATH"

DIST="$ROOT/dist"
WORK="$ROOT/target/android-apk"
mkdir -p "$DIST" "$WORK/classes" "$WORK/dex" "$WORK/compiled_res" "$WORK/lib/arm64-v8a" "$WORK/gen"

echo "==> [1/6] Cross-compiling stripped Rust binary for Android arm64 (aarch64-linux-android)..."
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$TOOLCHAIN/aarch64-linux-android24-clang"
export CC_aarch64_linux_android="$TOOLCHAIN/aarch64-linux-android24-clang"
export AR_aarch64_linux_android="$TOOLCHAIN/llvm-ar"
cargo build --release --manifest-path "$ROOT/Cargo.toml" \
    --target aarch64-linux-android \
    --no-default-features

ANDROID_BIN="$ROOT/target/aarch64-linux-android/release/crossxfer"
cp "$ANDROID_BIN" "$DIST/crossxfer-android-arm64"
cp "$ANDROID_BIN" "$WORK/lib/arm64-v8a/libcrossxfer.so"
chmod +x "$WORK/lib/arm64-v8a/libcrossxfer.so"

echo "==> [2/6] Compiling Android resources with aapt2..."
"$BUILD_TOOLS/aapt2" compile --dir "$ROOT/android/res" -o "$WORK/compiled_res/res.zip"
"$BUILD_TOOLS/aapt2" link \
    -o "$WORK/base.apk" \
    -I "$PLATFORM_JAR" \
    --manifest "$ROOT/android/AndroidManifest.xml" \
    --java "$WORK/gen" \
    "$WORK/compiled_res/res.zip" \
    --auto-add-overlay

echo "==> [3/6] Compiling Java sources with javac (JDK 17)..."
javac --release 11 -cp "$PLATFORM_JAR" -d "$WORK/classes" \
    "$WORK/gen/com/crossxfer/app/R.java" \
    "$ROOT/android/src/com/crossxfer/app/MainActivity.java"

echo "==> [4/6] Converting bytecode to DEX with d8..."
"$BUILD_TOOLS/d8" --lib "$PLATFORM_JAR" --output "$WORK/dex" \
    "$WORK/classes/com/crossxfer/app/"*.class

echo "==> [5/6] Packaging DEX + native Rust engine into APK..."
cp "$WORK/base.apk" "$WORK/unsigned.apk"
(cd "$WORK/dex" && zip -q -u "$WORK/unsigned.apk" classes.dex)
(cd "$WORK" && zip -q -0 -u "$WORK/unsigned.apk" lib/arm64-v8a/libcrossxfer.so)

"$BUILD_TOOLS/zipalign" -f -P 16 4 "$WORK/unsigned.apk" "$WORK/aligned.apk"

echo "==> [6/6] Signing & verifying CrossXfer-Android.apk..."
KEYSTORE="$WORK/debug.keystore"
if [ ! -f "$KEYSTORE" ]; then
    keytool -genkeypair -v -keystore "$KEYSTORE" -storepass android -alias crossxfer \
        -keypass android -keyalg RSA -keysize 2048 -validity 10000 \
        -dname "CN=CrossXfer,O=CrossXfer,C=US" >/dev/null 2>&1
fi

OUT_APK="$DIST/CrossXfer-Android.apk"
"$BUILD_TOOLS/apksigner" sign \
    --ks "$KEYSTORE" --ks-pass pass:android --key-pass pass:android --ks-key-alias crossxfer \
    --out "$OUT_APK" "$WORK/aligned.apk"

"$BUILD_TOOLS/apksigner" verify --verbose "$OUT_APK" | head -n 12
echo ""
ls -lh "$OUT_APK" "$DIST/crossxfer-android-arm64"
