#!/usr/bin/env bash
# Copy build artifacts out of the dev container's target volume to the host.
#
# Usage: scripts/export-bin.sh <container-path>... [-- <host-dir>]
#   scripts/export-bin.sh /target/spikes/release/spike-egui
#   scripts/export-bin.sh /target/release/foo -- /tmp/out
#
# Default host dir: dist/ in the repo (git-ignored). Linux binaries built in
# the container run on the host because the image base (Ubuntu 26.04) has the
# same glibc as the host (see docker/Dockerfile).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
dest="$REPO_ROOT/dist"
srcs=()
while [[ $# -gt 0 ]]; do
  case "$1" in
    --) dest="$2"; shift 2 ;;
    *) srcs+=("$1"); shift ;;
  esac
done
if [[ ${#srcs[@]} -eq 0 ]]; then
  echo "usage: scripts/export-bin.sh <container-path>... [-- <host-dir>]" >&2
  exit 2
fi
mkdir -p "$dest"
dest="$(cd "$dest" && pwd)"
# The destination is mounted at /export; files are copied with cp -L so
# symlinked artifacts become real files.
DEV_EXPORT_DIR="$dest" "$REPO_ROOT/scripts/dev.sh" bash -c 'cp -Lv "$@" /export/' _ "${srcs[@]}" \
  2>&1 | sed "s#/export/#$dest/#"
