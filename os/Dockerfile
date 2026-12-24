# Build tools for the console images and their boot test (D72), one stage each.

# 1. compile: Rust at this computer's own speed (no emulation on an Apple Silicon Mac),
#    building for the console's PC processor (x86_64). The app links only libc; graphics
#    libraries are loaded at run time, so a plain cross linker is enough.
#    xorriso swaps a new app into an existing .iso when only the app changed (D73); with
#    dosfstools and mtools it adds the Zcenery partition with the shows folder (D79).
FROM rust:1-trixie AS compile
#    It also builds for the Raspberry Pi 5 (aarch64, D182), with the other cross linker, and the
#    wing's Pico firmware (thumbv6m, D193).
RUN apt-get update && apt-get install -y --no-install-recommends xorriso dosfstools mtools \
    && if [ "$(dpkg --print-architecture)" != amd64 ]; then \
      apt-get install -y --no-install-recommends gcc-x86-64-linux-gnu libc6-dev-amd64-cross; \
    else \
      apt-get install -y --no-install-recommends gcc-aarch64-linux-gnu libc6-dev-arm64-cross; \
    fi \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add x86_64-unknown-linux-gnu aarch64-unknown-linux-gnu thumbv6m-none-eabi \
    && rustup component add llvm-tools
ENV CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-linux-gnu-gcc
ENV CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc

# 2. image: Debian live-build makes the .iso; it runs as amd64, like the image itself.
FROM debian:trixie AS image
RUN apt-get update && apt-get install -y live-build && rm -rf /var/lib/apt/lists/*

# 3. pi: makes the Raspberry Pi 5 image (D182) from Raspberry Pi OS Lite, running its arm64
#    programs through QEMU.
FROM debian:trixie AS pi
RUN apt-get update && apt-get install -y --no-install-recommends qemu-user-binfmt binfmt-support \
      xz-utils fdisk e2fsprogs dosfstools mtools jq ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# 4. boottest: QEMU for os/boot-test.sh, baked in so no apt-get on every release.
FROM debian:trixie AS boottest
RUN apt-get update && apt-get install -y --no-install-recommends qemu-system-x86 mtools python3 \
    && rm -rf /var/lib/apt/lists/*
