# iOS build template for the M2 spikes (THROWAWAY)

> **UNTESTED.** Written and reviewed on Linux only; it has never been run on
> a Mac. Expect to fix small things on the first run (record them in the
> evidence file). Only the Rust side was checked: both spikes pass
> `cargo check --release --target aarch64-apple-ios --bin spike-<name>` in
> the Linux dev container (no linking, no Apple SDK).

One parameterised setup for both spikes (decision D17: the UI framework must
run on a real iPhone before D12 is decided). It produces a signed `.app` for a
physical iPhone using a **free Apple ID** (Xcode automatic signing).

| File | Purpose |
|---|---|
| `project.yml.tmpl` | xcodegen spec: iOS 16+ app, automatic signing, all orientations, `UILaunchScreen`; a build phase runs `cargo build --release --target aarch64-apple-ios --bin spike-<name>` (pinned toolchain from `rust-toolchain.toml`) and copies the binary in as the app executable. |
| `build.sh <egui\|slint> [install]` | Renders the template (sed) into `build/<name>/`, runs `xcodegen` and `xcodebuild -allowProvisioningUpdates`, optionally installs with `xcrun devicectl`. |

Spike code notes:
- egui: iOS uses wgpu (Metal); the `glow` renderer and the clipboard/Wayland/X11
  features are not enabled on iOS (`spikes/egui/Cargo.toml`).
- slint: no change needed; Slint 1.19.1's winit backend always uses the Skia
  renderer (Metal) on iOS. `skia-bindings` downloads a prebuilt Skia during the
  first build (needs network).
- Both: a fixed safe-area inset (top 48 / bottom 48 pt, `spike_core::SAFE_INSET`)
  keeps the grid and buttons clear of the status bar / Dynamic Island and home
  indicator. Spike shortcut; real inset handling is M6. On Dynamic Island
  phones (top inset ~59 pt) the HUD may touch the island - not a failure.

## Mac prerequisites (one-time)

1. **Xcode 15 or newer** (Xcode 26 if the iPhone runs iOS 26) from the App
   Store, opened once, with the iOS platform installed (Xcode > Settings >
   Components). `sudo xcode-select -s /Applications/Xcode.app`.
   Xcode 26 needs macOS 15.6+, Xcode 16 needs macOS 14.5+ (the owner's
   MacBookPro11,4 needs OpenCore Legacy Patcher for either).
2. Tools: `brew install rustup xcodegen`, then `rustup-init -y` if `rustup`
   is not on `PATH` yet (Homebrew's rustup is keg-only: add
   `$(brew --prefix rustup)/bin` or `~/.cargo/bin` to `PATH`).
3. In the repo: `rustup target add aarch64-apple-ios` (run inside the repo so
   it is added to the pinned toolchain; `build.sh` does this too).
4. **Free Apple ID** in Xcode > Settings > Accounts > "+" > Apple ID. This
   creates a "Personal Team".
5. **Team ID** (10 characters, e.g. `AB12CD34EF`): in Xcode > Settings >
   Accounts > your Apple ID > Manage Certificates, add an "Apple Development"
   certificate if there is none, then read the `OU=` field:
   `security find-certificate -c "Apple Development" -p | openssl x509 -noout -subject`.
   (Personal Teams are not listed on developer.apple.com.)
6. iPhone: connect by USB, tap "Trust This Computer", then enable
   **Settings > Privacy & Security > Developer Mode** (the phone restarts).
   The switch only appears after Xcode has seen the phone once
   (Xcode > Window > Devices and Simulators).
7. After the first install the app will not launch until the developer
   certificate is trusted: **Settings > General > VPN & Device Management >
   (your Apple ID) > Trust**.

Free Apple ID limits: apps expire after **7 days** (rebuild/reinstall), at most
**3 sideloaded apps** per device, 10 App IDs per 7 days. Both spikes = 2 apps.

## Commands

```sh
export BIGA_IOS_TEAM=AB12CD34EF            # your Team ID
# optional, if Apple says "dev.biga.spike.egui is not available":
# export BIGA_IOS_BUNDLE=dev.<yourname>.spike
spikes/tools/ios/build.sh egui
spikes/tools/ios/build.sh slint

# install + launch (device id from the list)
xcrun devicectl list devices
export BIGA_IOS_DEVICE=<Identifier>
spikes/tools/ios/build.sh egui install
xcrun devicectl device process launch --console --device "$BIGA_IOS_DEVICE" dev.biga.spike.egui
```

If `xcodebuild` fails with a provisioning/signing error (common with free
accounts on the very first build), open the generated project once in Xcode:
`open spikes/tools/ios/build/egui/spike-egui.xcodeproj`, select the target >
Signing & Capabilities, tick "Automatically manage signing", pick the Personal
Team, select the iPhone as run destination and press Run (Cmd-R). After that
`build.sh` usually works from the command line too. Running from Xcode also
shows the app's stdout (the `STARTUP` line) in the debug console.

Output: `spikes/tools/ios/build/<name>/DerivedData/Build/Products/Release-iphoneos/spike-<name>.app`
(`build/` is git-ignored).

## Evidence to capture

Write `docs/spike-evidence/{egui,slint}-ios.txt` (same style as the Android
files) and screenshots `docs/spike-evidence/{egui,slint}-ios-full.png`
(side + volume-up; AirDrop/Photos to the Mac), plus a zoomed-in one
`{egui,slint}-ios-max.png`.

- Device model, iOS version (Settings > General > About), Mac model + macOS
  version, `xcodebuild -version`, `rustc --version` (in the repo).
- Full `build.sh` output tail and any fixes needed to this template.
- `.app` size (`du -sh` printed by `build.sh`) and binary size.
- `STARTUP first_frame_epoch_ms=...` line from the Xcode console (or
  `devicectl ... --console`), **5 cold launches** (swipe the app away between
  runs); note the tap time / launch time to compute launch -> first frame.

| Check | What | Result |
|---|---|---|
| I1 | Whole year (12 x 31 grid, title, JAN..DEC) visible at launch in portrait, nothing under the status bar / home indicator | |
| I2 | Pinch-zoom from full year to a single day filling the screen | |
| I3 | One-finger pan (drag) | |
| I4 | On-screen + / - / Fit (and arrows) reachable and working | |
| I5 | Rotation portrait <-> landscape re-fits / keeps zoom | |
| I6 | Launch -> first frame, median of 5 cold launches (ms) | |
| I7 | App size (`.app`, MB) | |
| I8 | "2k events" toggle, then pan: smooth / stutter (describe) | |
