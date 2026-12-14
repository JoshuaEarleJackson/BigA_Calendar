#!/usr/bin/env bash
# THROWAWAY M2 spike helper: print the path of the shared Android debug
# keystore, creating it on first use. Run inside the dev container.
#
# One key for every spike APK and every container run, so `adb install -r`
# upgrades in place instead of failing on a signature mismatch. It lives in
# the cargo-home volume, never in the repository. Alias/passwords are the
# well-known Android debug defaults (androiddebugkey / android).
set -euo pipefail

ks=/cargo-home/android-debug.keystore

if [[ ! -f "$ks" ]]; then
  keytool -genkeypair -keystore "$ks" -alias androiddebugkey -keyalg RSA \
    -keysize 2048 -validity 10000 -dname "CN=Android Debug,O=Android,C=US" \
    -storepass android -keypass android >/dev/null
fi
echo "$ks"
