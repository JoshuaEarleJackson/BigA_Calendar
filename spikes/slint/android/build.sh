#!/usr/bin/env bash
# THROWAWAY M2 spike: build the Slint debug APK (arm64-v8a, NativeActivity).
# Run in the dev container:  scripts/dev.sh spikes/slint/android/build.sh
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
export CARGO_TARGET_DIR=/target/spikes
# Slint's Android backend compiles a Java helper in its build script; its
# android.jar autodetection fails on the image's SDK layout, so pin it (same
# platform native-apk.sh links against).
export ANDROID_JAR="$ANDROID_HOME/platforms/android-34/android.jar"
cargo ndk -t arm64-v8a --platform 31 build --release --lib
../tools/native-apk.sh "$CARGO_TARGET_DIR/aarch64-linux-android/release/libspike_slint.so" \
  dev.biga.spike.slint "BigA spike slint" /work/dist/spike-slint-debug.apk
