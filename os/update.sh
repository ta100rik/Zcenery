#!/bin/bash
# Makes a console update for a USB stick (D208): the app for laptop consoles (x86_64) and
# Raspberry Pi consoles (aarch64) plus the wing's firmware, signed with the release key.
#   bash os/update.sh [notes.txt]        (or: make update NOTES=notes.txt)
# Needs Docker (as for make iso) and the release key on this computer, made once with
#   zcenery-studio --release-key "Your name"     (it lives in ~/.zcenery-release)
# The update ends up in vm/zcenery-update/: copy that folder to the top of a USB stick, plug
# the stick into the console and pick Settings › System › Update. The notes file (optional)
# holds what's new, one line each; the console shows it before installing.
set -euo pipefail

REPO=$(cd "$(dirname "$0")/.." && pwd)
cd "$REPO"
fail() { echo "✗ $1" >&2; exit 1; }

if command -v docker >/dev/null; then DOCKER=docker
elif command -v nerdctl >/dev/null; then DOCKER=nerdctl
elif command -v podman >/dev/null; then DOCKER=podman
else fail "Building needs Docker Desktop or Rancher Desktop."; fi
"$DOCKER" info >/dev/null 2>&1 || fail "$DOCKER is not running. Start Docker Desktop or Rancher Desktop and run this again."

KEY=${ZCENERY_RELEASE_DIR:-$HOME/.zcenery-release}
[ -d "$KEY" ] || fail "No release key in $KEY: make it once with zcenery-studio --release-key \"Your name\"."
NOTES=${1:-}
[ -z "$NOTES" ] || [ -f "$NOTES" ] || fail "No notes file $NOTES."

if COMMIT=$(git rev-parse --short HEAD 2>/dev/null); then
  WHEN=$(git log -1 --format=%cd --date=format:%Y%m%d-%H%M)
  git diff --quiet HEAD 2>/dev/null || COMMIT="$COMMIT+changes"
else
  COMMIT=unknown WHEN=$(date +%Y%m%d)
fi
BUILD="$WHEN ($COMMIT)"
echo "Building $BUILD ..."

"$DOCKER" build -q --target compile -t zcenery-compile os >/dev/null || fail "Making the compile container failed."
rm -rf vm/zcenery-update
mkdir -p vm
[ -z "$NOTES" ] || cp "$NOTES" vm/.update-notes.txt
[ -n "$NOTES" ] || : > vm/.update-notes.txt
# Both apps, the wing firmware, then the app that runs in this container signs the update.
"$DOCKER" run --rm -v "$REPO":/src -w /src \
  -v zcenery-cargo:/usr/local/cargo/registry -v zcenery-cargo-target:/target \
  -v "$KEY":/key:ro -e ZCENERY_RELEASE_DIR=/key \
  -e CARGO_TARGET_DIR=/target -e ZCENERY_BUILD="$BUILD" zcenery-compile sh -c '
    set -e
    for t in x86_64 aarch64; do
      cargo build --release --locked -j $(nproc) -p lc-app --target $t-unknown-linux-gnu >&2
      mkdir -p /tmp/u/$t && cp /target/$t-unknown-linux-gnu/release/zcenery /tmp/u/$t/zcenery-$t
    done
    sh os/wing-firmware.sh /tmp/u/wing >&2
    /tmp/u/$(uname -m)/zcenery-$(uname -m) --console-update "$1" vm/.update-notes.txt vm/zcenery-update \
      console-x86_64=/tmp/u/x86_64/zcenery-x86_64 console-aarch64=/tmp/u/aarch64/zcenery-aarch64 \
      wing-programmer=/tmp/u/wing/programmer.bin wing-fader-module=/tmp/u/wing/fader-module.bin' \
  sh "$BUILD" || fail "Building or signing the update failed."
rm -f vm/.update-notes.txt
echo "✓ Ready: vm/zcenery-update. Copy that folder to the top of a USB stick, then on the console:"
echo "  Settings › System › Update › Look for an update."
