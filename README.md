# BigA Calendar

A big-picture planning calendar: one continuous, zoomable year canvas
(12 month rows x 31 columns, each month starting in the first column,
inspired by `BAC2027-BLUE-00.webp`), written in Rust. Beta targets: Linux
desktop first, then Android 12+. Later: iOS, macOS, Windows.

Status: M0 foundation done; **M2 framework spike in progress**. Throwaway
spikes in `spikes/` (egui and Slint) are built and smoke-tested on Linux and
on an Android phone; the iPhone proof is pending (D17), and the UI framework
(D12) is not chosen yet. Owner amendments: no accessibility requirements
(D16); the year grid is 12 rows x 31 columns (D1). See `docs/decisions.md`
and `docs/spike-evidence/`. No domain/app code yet (`cal-domain` is a
placeholder).

## Prerequisites

Only **git** and **docker** on the host (rootless Docker is recommended and
is what the owner uses). Every toolchain - Rust, Android SDK/NDK, Java,
cargo-deny, cargo-audit, complexity tools - lives in the dev image built
from `docker/Dockerfile`.

## Commands

```sh
# Run anything in the dev container (image is built on first use, ~several GB).
scripts/dev.sh cargo test --workspace
scripts/dev.sh bash                      # interactive shell

# Full local CI (the same suite the pre-push hook runs).
scripts/dev.sh ci/check.sh

# Enable the pre-push hook (once per clone). Every push then runs the full
# ci/check.sh (a few minutes).
git config core.hooksPath .githooks

# Complexity gate only / its self-test.
scripts/dev.sh tools/complexity/check.sh
scripts/dev.sh tools/complexity/test.sh

# Android device access (adb) from the container.
ANDROID_USB=1 scripts/dev.sh adb devices

# M2 spikes: debug APKs to dist/, then install on the phone.
scripts/dev.sh spikes/egui/android/build.sh
scripts/dev.sh spikes/slint/android/build.sh
ANDROID_USB=1 scripts/dev.sh adb install -r dist/spike-<egui|slint>-debug.apk
# iOS (on a Mac, untested): see spikes/tools/ios/README.md

# Force a dev image rebuild.
DEV_REBUILD=1 scripts/dev.sh true
```

`scripts/dev.sh` mounts the repo at `/work`, keeps the cargo home and the
target dir in named volumes (`biga-cal-cargo-home`, `biga-cal-target`), uses
`$DOCKER_HOST` or the rootless socket `/run/user/$UID/docker.sock`, and
rebuilds the image when `docker/Dockerfile` or `rust-toolchain.toml` changes.
With rootless Docker the container runs as root, which maps to your host user,
so files written to the repo stay owned by you; with rootful Docker it runs as
your uid:gid instead.

## Layout

- `crates/` - Rust workspace members (`cal-domain`: UI-independent domain).
- `ci/check.sh` - local CI suite.
- `tools/complexity/` - cyclomatic complexity gate (max 7) + fixtures.
- `docker/`, `scripts/` - dev container.
- `docs/` - decisions, policies, complexity rules.
- `spikes/` - throwaway M2 framework spikes (never imported by `crates/`).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in the work by you, as defined in the Apache-2.0
license, shall be dual licensed as above, without any additional terms or
conditions.
