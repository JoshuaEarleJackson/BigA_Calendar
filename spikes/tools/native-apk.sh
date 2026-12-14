#!/usr/bin/env bash
# THROWAWAY M2 spike helper: package a Rust NativeActivity cdylib as a
# debug-signed arm64-v8a APK using only the Android SDK build-tools (aapt2,
# zipalign, apksigner) - no Gradle, no cargo-apk/xbuild (both unmaintained).
# Run inside the dev container.
#
# Usage: spikes/tools/native-apk.sh <lib.so> <package> <label> <out.apk>
#   lib.so   e.g. /target/spikes/egui/aarch64-linux-android/release/libspike_egui.so
#
# The debug keystore lives in the cargo-home volume (/cargo-home), never in the
# repository.
set -euo pipefail

if [[ $# -ne 4 ]]; then
  echo "usage: $0 <lib.so> <package> <label> <out.apk>" >&2
  exit 2
fi
so="$1" pkg="$2" label="$3" out="$4"
bt="$ANDROID_HOME/build-tools/$(ls "$ANDROID_HOME/build-tools" | sort -V | tail -1)"
jar="$ANDROID_HOME/platforms/android-34/android.jar"
ks=/cargo-home/android-debug.keystore
libname="$(basename "$so" .so)"
libname="${libname#lib}"

if [[ ! -f "$ks" ]]; then
  keytool -genkeypair -keystore "$ks" -alias androiddebugkey -keyalg RSA \
    -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US" \
    -storepass android -keypass android >/dev/null
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
cat > "$tmp/AndroidManifest.xml" <<EOF
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android"
    package="$pkg" android:versionCode="1" android:versionName="0.0.0">
  <application android:label="$label" android:hasCode="false"
      android:extractNativeLibs="true">
    <activity android:name="android.app.NativeActivity" android:exported="true"
        android:launchMode="singleTask"
        android:configChanges="orientation|screenSize|screenLayout|keyboardHidden|uiMode|density">
      <meta-data android:name="android.app.lib_name" android:value="$libname"/>
      <intent-filter>
        <action android:name="android.intent.action.MAIN"/>
        <category android:name="android.intent.category.LAUNCHER"/>
      </intent-filter>
    </activity>
  </application>
</manifest>
EOF

"$bt/aapt2" link -o "$tmp/base.apk" --manifest "$tmp/AndroidManifest.xml" \
  -I "$jar" --min-sdk-version 31 --target-sdk-version 34 --debug-mode
mkdir -p "$tmp/lib/arm64-v8a"
cp "$so" "$tmp/lib/arm64-v8a/"
(cd "$tmp" && zip -q -r base.apk lib)
"$bt/zipalign" -P 16 -f 4 "$tmp/base.apk" "$tmp/aligned.apk"
mkdir -p "$(dirname "$out")"
"$bt/apksigner" sign --ks "$ks" --ks-pass pass:android --key-pass pass:android \
  --out "$out" "$tmp/aligned.apk"
"$bt/apksigner" verify "$out"
ls -l "$out"
