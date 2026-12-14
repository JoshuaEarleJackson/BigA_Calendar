# BigA Calendar development/CI container.
#
# All toolchains live here; the host only needs git + docker.
# Base must have glibc <= host glibc so Linux binaries built here run on the host
# (host: Ubuntu 26.04, glibc 2.43).
#
# Build via scripts/dev.sh (it passes the repo root as build context).
FROM ubuntu:26.04

ARG DEBIAN_FRONTEND=noninteractive

# ---- System packages -------------------------------------------------------
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential pkg-config curl ca-certificates git unzip \
      python3 python3-pip pipx \
      libwayland-dev libxkbcommon-dev libvulkan-dev \
      openjdk-17-jdk-headless \
 && rm -rf /var/lib/apt/lists/*

# ---- Rust (rustup pinned, toolchain from rust-toolchain.toml) -------------
ARG RUSTUP_VERSION=1.29.3
ARG RUSTUP_SHA256=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
ENV RUSTUP_HOME=/usr/local/rustup \
    CARGO_HOME=/usr/local/cargo \
    PATH=/usr/local/cargo/bin:$PATH
COPY rust-toolchain.toml /tmp/toolchain/rust-toolchain.toml
RUN curl -fsSLo /tmp/rustup-init \
      "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init" \
 && echo "${RUSTUP_SHA256}  /tmp/rustup-init" | sha256sum -c - \
 && chmod +x /tmp/rustup-init \
 && /tmp/rustup-init -y --no-modify-path --profile minimal --default-toolchain none \
 && rm /tmp/rustup-init \
 && cd /tmp/toolchain \
 && rustup toolchain install \
 && rustup default "$(sed -n 's/^channel *= *"\(.*\)"/\1/p' rust-toolchain.toml)" \
 && rustc --version && cargo --version && cargo fmt --version && cargo clippy --version

# ---- Cargo tools (exact versions, --locked) --------------------------------
RUN cargo install --locked cargo-ndk@4.1.2
RUN cargo install --locked cargo-deny@0.22.3
RUN cargo install --locked cargo-audit@0.23.0
# rust-code-analysis-cli 0.0.25 was evaluated and rejected as the complexity
# tool (see docs/complexity.md), so it is not installed.
RUN rm -rf /usr/local/cargo/registry /usr/local/cargo/git

# ---- Python tools (lizard = cyclomatic complexity gate) --------------------
ENV PIPX_HOME=/opt/pipx PIPX_BIN_DIR=/usr/local/bin
RUN pipx install lizard==1.26.1 && lizard --version

# ---- Android SDK / NDK -----------------------------------------------------
ARG ANDROID_CMDLINE_TOOLS_BUILD=17093898
ARG ANDROID_CMDLINE_TOOLS_SHA1=004febf4fc1c08a429c3a8bb9811ce5b48c69652
ARG ANDROID_PLATFORM=android-34
ARG ANDROID_BUILD_TOOLS=37.0.0
ARG ANDROID_NDK_VERSION=30.0.16248370
ENV ANDROID_HOME=/opt/android-sdk \
    ANDROID_SDK_ROOT=/opt/android-sdk \
    ANDROID_NDK_HOME=/opt/android-sdk/ndk/${ANDROID_NDK_VERSION} \
    ANDROID_NDK_ROOT=/opt/android-sdk/ndk/${ANDROID_NDK_VERSION}
ENV PATH=$PATH:$ANDROID_HOME/cmdline-tools/latest/bin:$ANDROID_HOME/platform-tools
RUN mkdir -p "$ANDROID_HOME/cmdline-tools" \
 && curl -fsSLo /tmp/cmdline-tools.zip \
      "https://dl.google.com/android/repository/commandlinetools-linux-${ANDROID_CMDLINE_TOOLS_BUILD}_latest.zip" \
 && echo "${ANDROID_CMDLINE_TOOLS_SHA1}  /tmp/cmdline-tools.zip" | sha1sum -c - \
 && unzip -q /tmp/cmdline-tools.zip -d /tmp/cmdline-tools \
 && mv /tmp/cmdline-tools/cmdline-tools "$ANDROID_HOME/cmdline-tools/latest" \
 && rm -rf /tmp/cmdline-tools /tmp/cmdline-tools.zip \
 && yes | sdkmanager --licenses > /dev/null \
 && sdkmanager --install \
      "platform-tools" \
      "platforms;${ANDROID_PLATFORM}" \
      "build-tools;${ANDROID_BUILD_TOOLS}" \
      "ndk;${ANDROID_NDK_VERSION}" > /dev/null \
 && test -d "$ANDROID_NDK_HOME"

# ---- M2 framework spike tooling (spikes/, not used by crates/) -------------
# Own layers after the SDK so adding them did not invalidate the cache above.
# - Tauri v2 Linux build deps (WebKitGTK 4.1 + GTK3) and tauri-cli.
# - zip: packaging NativeActivity APKs in spikes/tools/native-apk.sh.
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev libsoup-3.0-dev \
      libssl-dev zip \
 && rm -rf /var/lib/apt/lists/*
RUN cargo install --locked tauri-cli@2.13.0 \
 && rm -rf /usr/local/cargo/registry /usr/local/cargo/git
# - Android: compileSdk 37 (Tauri 2.13 template / AGP 9.5) and Gradle 9.9.2 for
#   the GameActivity project of the egui spike (Tauri uses its own wrapper).
#   GRADLE_USER_HOME sits in the cargo-home volume so downloads persist.
#   NDK_HOME is the variable tauri-cli reads.
RUN sdkmanager --install "platforms;android-37.0" > /dev/null
ARG GRADLE_VERSION=9.9.2
ARG GRADLE_SHA256=971fcd7150ca4ba04852c0b2ca0d2d0ab9468e14b03473eab19528809914c76b
RUN curl -fsSLo /tmp/gradle.zip \
      "https://services.gradle.org/distributions/gradle-${GRADLE_VERSION}-bin.zip" \
 && echo "${GRADLE_SHA256}  /tmp/gradle.zip" | sha256sum -c - \
 && unzip -q /tmp/gradle.zip -d /opt \
 && rm /tmp/gradle.zip \
 && ln -s "/opt/gradle-${GRADLE_VERSION}/bin/gradle" /usr/local/bin/gradle
ENV GRADLE_USER_HOME=/cargo-home/gradle \
    NDK_HOME=$ANDROID_NDK_HOME

# ---- Runtime layout --------------------------------------------------------
# Tool binaries stay in /usr/local/cargo/bin (on PATH). The mutable cargo home
# (registry, git checkouts, advisory DBs) and the target dir are separate paths
# so scripts/dev.sh can back them with named volumes.
# World-writable so the image also works with rootful docker + --user uid:gid.
# With rootless docker (owner's setup) the container runs as root, which maps
# to the host user, so bind-mounted files stay owned by the host user.
RUN mkdir -p /cargo-home /target \
 && chmod 1777 /cargo-home /target \
 && chmod -R a+rwX /usr/local/rustup /usr/local/cargo
ENV CARGO_HOME=/cargo-home \
    CARGO_TARGET_DIR=/target

WORKDIR /work
