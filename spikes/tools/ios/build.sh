#!/usr/bin/env bash
# THROWAWAY M2 spike: build (and optionally install) one spike as a signed
# iOS .app for a physical iPhone. Run on a Mac (NOT in the Linux dev
# container). UNTESTED - see README.md in this directory.
#
# Usage: spikes/tools/ios/build.sh <egui|slint> [install]
#
# Environment:
#   BIGA_IOS_TEAM     required: 10-character Apple Team ID (free Apple ID ok).
#   BIGA_IOS_BUNDLE   bundle id prefix, default dev.biga.spike (change it if
#                     Apple says the identifier is not available).
#   BIGA_IOS_DEVICE   required with "install": device identifier or name as
#                     shown by `xcrun devicectl list devices`.
set -euo pipefail

usage() {
  echo "usage: $0 <egui|slint> [install]" >&2
  exit 2
}

[[ $# -ge 1 && $# -le 2 ]] || usage
spike="$1"
[[ "$spike" == egui || "$spike" == slint ]] || usage
: "${BIGA_IOS_TEAM:?set BIGA_IOS_TEAM to your Apple Team ID (see README.md)}"
bundle="${BIGA_IOS_BUNDLE:-dev.biga.spike}.$spike"

here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
repo="$(cd "$here/../../.." && pwd)"
out="$here/build/$spike"
app="$out/DerivedData/Build/Products/Release-iphoneos/spike-$spike.app"

mkdir -p "$out"
sed -e "s|@SPIKE@|$spike|g" -e "s|@TEAM@|$BIGA_IOS_TEAM|g" \
  -e "s|@BUNDLE@|$bundle|g" -e "s|@REPO@|$repo|g" \
  "$here/project.yml.tmpl" > "$out/project.yml"

# Inside the repo so rustup applies it to the pinned toolchain.
(cd "$repo" && rustup target add aarch64-apple-ios)

xcodegen generate --spec "$out/project.yml" --project "$out"
xcodebuild -project "$out/spike-$spike.xcodeproj" -scheme "spike-$spike" \
  -configuration Release -destination 'generic/platform=iOS' \
  -derivedDataPath "$out/DerivedData" \
  -allowProvisioningUpdates -allowProvisioningDeviceRegistration build

echo "app: $app"
du -sh "$app"
ls -l "$app/spike-$spike"

if [[ "${2:-}" == install ]]; then
  device="${BIGA_IOS_DEVICE:?set BIGA_IOS_DEVICE (xcrun devicectl list devices)}"
  xcrun devicectl device install app --device "$device" "$app"
  echo "launch: xcrun devicectl device process launch --console --device $device $bundle"
fi
