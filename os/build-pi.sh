#!/bin/bash
# Builds the Zcenery image for a Raspberry Pi 5 (D182), in containers like os/build-iso.sh:
#   bash os/build-pi.sh        (or: make pi)
# Needs Docker Desktop or Rancher Desktop. The image ends up in vm/zcenery-pi5-arm64.img;
# write it to an SD card (or a USB stick) with Raspberry Pi Imager ("Use custom"),
# balenaEtcher or dd, and start the Pi 5 from it.
# The base is the newest Raspberry Pi OS Lite (arm64); it is downloaded once into vm/pi-base/
# and checked against its SHA-256.
set -euo pipefail

REPO=$(cd "$(dirname "$0")/.." && pwd)
cd "$REPO"
fail() { echo "✗ $1" >&2; exit 1; }

if command -v docker >/dev/null; then DOCKER=docker
elif command -v nerdctl >/dev/null; then DOCKER=nerdctl
else fail "Building needs Docker Desktop or Rancher Desktop."; fi
"$DOCKER" info >/dev/null 2>&1 || fail "$DOCKER is not running. Start Docker Desktop or Rancher Desktop and run this again."

if COMMIT=$(git rev-parse --short HEAD 2>/dev/null); then
  WHEN=$(git log -1 --format=%cd --date=format:%Y%m%d-%H%M)
  git diff --quiet HEAD 2>/dev/null || COMMIT="$COMMIT+changes"
else
  COMMIT=unknown WHEN=$(date +%Y%m%d)
fi
BUILD="pi $WHEN ($COMMIT)"
TARGET=aarch64-unknown-linux-gnu
BIN=/target/$TARGET/release/zcenery

# 1. The base: the newest Raspberry Pi OS Lite, once.
mkdir -p vm/pi-base
URL=$(curl -fsSI https://downloads.raspberrypi.com/raspios_lite_arm64_latest |
  sed -n 's/^location: *//Ip' | tr -d '\r')
[ -n "$URL" ] || fail "Could not reach downloads.raspberrypi.com."
BASE=vm/pi-base/$(basename "$URL")
if [ ! -f "$BASE" ]; then
  echo "Downloading $(basename "$URL") ..."
  curl -fL --progress-bar -o "$BASE.part" "$URL"
  WANT=$(curl -fsSL "$URL.sha256" | cut -d' ' -f1)
  GOT=$( (command -v sha256sum >/dev/null && sha256sum "$BASE.part") || shasum -a 256 "$BASE.part")
  [ "${GOT%% *}" = "$WANT" ] || { rm -f "$BASE.part"; fail "The download does not match its SHA-256."; }
  mv "$BASE.part" "$BASE"
fi

# 2. The app for the Pi's processor.
echo "Building $BUILD ..."
"$DOCKER" build -q --target compile -t zcenery-compile os >/dev/null || fail "Making the compile container failed."
"$DOCKER" build -q --target pi --platform linux/amd64 -t zcenery-pi os >/dev/null || fail "Making the Pi container failed."
"$DOCKER" run --rm -v "$REPO":/src -w /src \
  -v zcenery-cargo:/usr/local/cargo/registry -v zcenery-cargo-target:/target \
  -e CARGO_TARGET_DIR=/target -e ZCENERY_BUILD="$BUILD" zcenery-compile sh -c "
    cargo build --release --locked -j \$(nproc) -p lc-app --target $TARGET &&
    install -D -m 755 $BIN /src/vm/pi-base/zcenery &&
    sh os/wing-firmware.sh /src/vm/pi-base/wing" || fail "Compiling the app or the wing firmware failed."

# 3. The image.
rm -f vm/zcenery-pi5-arm64.img vm/zcenery-pi5-arm64.build
"$DOCKER" run --rm --privileged --platform linux/amd64 -v "$REPO":/src -w /src zcenery-pi \
  bash os/pi/build.sh "$BASE" vm/pi-base/zcenery vm/zcenery-pi5-arm64.img vm/pi-base/wing ||
  fail "Making the Pi image failed."
# Which commit the image is, so os/release.sh only publishes an image of the commit it releases.
echo "$COMMIT" > vm/zcenery-pi5-arm64.build
echo "✓ Ready: vm/zcenery-pi5-arm64.img. Write it to an SD card and start the Pi 5 from it."
