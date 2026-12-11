#!/usr/bin/env bash
# Builds the Rust engine for Android and copies libaudio_engine.so into the
# Android app (androidApp/src/main/jniLibs/<abi>/).
#
# Usage:  scripts/build-android-lib.sh            (arm64-v8a, Apple Silicon emulators/phones)
#         ABIS="arm64-v8a x86_64" scripts/build-android-lib.sh
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d "$HOME/Library/Android/sdk/ndk/"* | tail -1)}"
echo "Using NDK: $ANDROID_NDK_HOME"

TARGETS=()
for abi in ${ABIS:-arm64-v8a}; do TARGETS+=("-t" "$abi"); done

cd "$ROOT/audio_engine"
# -P 26: AAudio (used by cpal) requires Android 8.0 / API 26 or newer.
cargo ndk "${TARGETS[@]}" -P 26 -o "$ROOT/app/androidApp/src/main/jniLibs" build --release
echo "Done. Libraries:"
find "$ROOT/app/androidApp/src/main/jniLibs" -name "*.so"
