#!/bin/sh
# Builds the wing's Pico firmware (D193) as the .bin files the console sends to the wing, into
# the folder given (programmer.bin, fader-module.bin). os/build-iso.sh and os/build-pi.sh put
# them next to the app on the stick or SD card (zcenery/wing); /usr/share/zcenery/wing points
# there, and Settings › Screens & wing › Update wing firmware shows when they are present.
# Needs the thumbv6m-none-eabi target and llvm-tools (the compile container has both).
set -eu
out=$(realpath -m "$1")
cd "$(dirname "$0")/../firmware"
cargo build --release --locked
dir=${CARGO_TARGET_DIR:-target}/thumbv6m-none-eabi/release
objcopy=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/host: //p')/bin/llvm-objcopy
mkdir -p "$out"
for board in programmer fader-module; do
  "$objcopy" -O binary "$dir/zcenery-$board" "$out/$board.bin"
done
