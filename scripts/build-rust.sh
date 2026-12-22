#!/bin/sh
set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
COUCHJET="$ROOT/third_party/couchjet"
APP="$ROOT/app"

export PATH="$HOME/.cargo/bin:$PATH"

PROFILE="${1:-debug}"
FLAG=""

case "$PROFILE" in
  debug) ;;
  release) FLAG="--release" ;;
  *) echo "usage: build-rust.sh [debug|release]" >&2; exit 1 ;;
esac

export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:?Android NDK path is required}"

TARGET="$COUCHJET/target/android"
HOST_TARGET="$COUCHJET/target/android-host"

JNI="$APP/build/rustJniLibs/arm64-v8a"
GEN="$APP/build/generated/uniffi"

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

cd "$COUCHJET"

CARGO_TARGET_DIR="$TARGET" cargo ndk -t arm64-v8a -P 30 -o "$TMP/jni" rustc --locked -p rp-ffi --lib --crate-type cdylib $FLAG

mkdir -p "$JNI"
cp "$TMP/jni/arm64-v8a/librp_ffi.so" "$JNI/librp_ffi.so"

CARGO_TARGET_DIR="$HOST_TARGET" cargo run --locked --quiet -p rp-ffi --features cli --bin uniffi-bindgen -- \
  generate --library "$TARGET/aarch64-linux-android/$PROFILE/librp_ffi.so" \
  --config "$COUCHJET/apps/android/uniffi.toml" \
  --language kotlin --out-dir "$TMP/kt" --no-format

mkdir -p "$GEN/uniffi/rp_ffi"
cp "$TMP/kt/uniffi/rp_ffi/rp_ffi.kt" "$GEN/uniffi/rp_ffi/rp_ffi.kt"
