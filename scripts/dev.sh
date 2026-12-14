#!/usr/bin/env bash
# Run a command inside the BigA Calendar dev container.
#
# Usage: scripts/dev.sh <cmd...>
#   scripts/dev.sh ci/check.sh
#   scripts/dev.sh cargo test -p cal-domain
#   scripts/dev.sh bash                     # interactive shell
#
# Environment:
#   DOCKER_HOST      honoured if set; otherwise the rootless socket
#                    unix:///run/user/$UID/docker.sock is used when present.
#   ANDROID_USB=1    pass /dev/bus/usb into the container (adb to a phone).
#   DEV_REBUILD=1    force an image rebuild.
#   DEV_EXPORT_DIR   host dir mounted at /export (used by scripts/export-bin.sh).
#
# The image is (re)built automatically when it is missing or when
# docker/Dockerfile or rust-toolchain.toml changed since it was built.
set -euo pipefail

IMAGE=biga-cal-dev
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

if [[ $# -eq 0 ]]; then
  echo "usage: scripts/dev.sh <cmd...>" >&2
  exit 2
fi

if [[ -z "${DOCKER_HOST:-}" && -S "/run/user/$(id -u)/docker.sock" ]]; then
  export DOCKER_HOST="unix:///run/user/$(id -u)/docker.sock"
fi

inputs_hash() {
  cat "$REPO_ROOT/docker/Dockerfile" "$REPO_ROOT/rust-toolchain.toml" \
    | sha256sum | cut -d' ' -f1
}

ensure_image() {
  local want have
  want="$(inputs_hash)"
  have="$(docker image inspect "$IMAGE" \
    --format '{{ index .Config.Labels "biga.inputs-hash" }}' 2>/dev/null || true)"
  if [[ "${DEV_REBUILD:-0}" == "1" || "$have" != "$want" ]]; then
    echo "dev.sh: building image $IMAGE (inputs hash ${want:0:12})" >&2
    docker build \
      --label "biga.inputs-hash=$want" \
      -f "$REPO_ROOT/docker/Dockerfile" \
      -t "$IMAGE" \
      "$REPO_ROOT" >&2
  fi
}

run_args() {
  RUN_ARGS=(--rm -i
    -v "$REPO_ROOT:/work"
    -v biga-cal-cargo-home:/cargo-home
    -v biga-cal-target:/target
    -w /work)
  [[ -t 0 && -t 1 ]] && RUN_ARGS+=(-t)
  # Rootless docker maps container root to the host user, so run as root there.
  # With rootful docker, run as the host user to keep file ownership sane.
  if ! docker info --format '{{.SecurityOptions}}' 2>/dev/null | grep -q rootless; then
    RUN_ARGS+=(--user "$(id -u):$(id -g)" -e HOME=/tmp)
  fi
  if [[ -n "${DEV_EXPORT_DIR:-}" ]]; then
    RUN_ARGS+=(-v "$DEV_EXPORT_DIR:/export")
  fi
  if [[ "${ANDROID_USB:-0}" == "1" ]]; then
    # The container is --rm, so adb's ~/.android key must live in the
    # cargo-home volume or the phone's USB-debugging authorization never sticks.
    RUN_ARGS+=(--device /dev/bus/usb -e HOME=/cargo-home/adb-home)
  fi
}

ensure_image
run_args
exec docker run "${RUN_ARGS[@]}" "$IMAGE" "$@"
