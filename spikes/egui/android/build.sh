#!/usr/bin/env bash
# THROWAWAY M2 spike: build the egui debug APK (arm64-v8a). Run in the dev
# container:  scripts/dev.sh spikes/egui/android/build.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")"
export CARGO_TARGET_DIR=/target/spikes
(cd .. && cargo ndk -t arm64-v8a --platform 31 -o android/app/src/main/jniLibs \
  build --release --lib)
# Same persistent debug key as the Slint APK (read by app/build.gradle.kts), so
# `adb install -r` works across container runs without an uninstall.
BIGA_DEBUG_KEYSTORE="$(../../tools/debug-keystore.sh)"
export BIGA_DEBUG_KEYSTORE
gradle --no-daemon -q assembleDebug
mkdir -p /work/dist
cp app/build/outputs/apk/debug/app-debug.apk /work/dist/spike-egui-debug.apk
ls -l /work/dist/spike-egui-debug.apk
