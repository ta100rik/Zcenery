#!/bin/bash
# Builds the app and the live .iso on this computer, in a container (D72).
# Needs Docker Desktop or Rancher Desktop (docker with moby, nerdctl with containerd); no make,
# no Xcode. The .iso and the VirtualBox script end up in vm/. Run from anywhere:
#   bash os/build-iso.sh
# The containers keep the Rust build and the Debian packages in volumes, so the next build is faster.
# The OS image and the app build at the same time, each on every CPU core Docker gives them.
set -euo pipefail

REPO=$(cd "$(dirname "$0")/.." && pwd)
cd "$REPO"
fail() { echo "✗ $1" >&2; exit 1; }

if command -v docker >/dev/null; then DOCKER=docker
elif command -v nerdctl >/dev/null; then DOCKER=nerdctl
elif command -v podman >/dev/null; then DOCKER=podman
else fail "Building needs Docker Desktop, Rancher Desktop or Podman."; fi
# Podman mounts named volumes nodev,noexec by default; debootstrap needs device files and programs there.
LB_OPTS=""; [ "$DOCKER" = podman ] && LB_OPTS=":dev,exec,suid"
"$DOCKER" info >/dev/null 2>&1 || fail "$DOCKER is not running. Start Docker Desktop or Rancher Desktop and run this again."

# Every image is numbered by its commit and that commit's date (shown in Settings);
# "+changes" when there were edits not committed yet.
if COMMIT=$(git rev-parse --short HEAD 2>/dev/null); then
  WHEN=$(git log -1 --format=%cd --date=format:%Y%m%d-%H%M)
  git diff --quiet HEAD 2>/dev/null || COMMIT="$COMMIT+changes"
else
  COMMIT=unknown WHEN=$(date +%Y%m%d)
fi
BUILD="local $WHEN ($COMMIT)"
TARGET=x86_64-unknown-linux-gnu
BIN=/target/$TARGET/release/zcenery

CPUS=$("$DOCKER" info --format '{{.NCPU}}' 2>/dev/null || echo "?")
echo "Building $BUILD on $CPUS CPU cores (the first time takes a while) ..."
# The two build containers at the same time.
"$DOCKER" build -q --target compile -t zcenery-compile os >/dev/null & C=$!
"$DOCKER" build -q --target image --platform linux/amd64 -t zcenery-image os >/dev/null & I=$!
wait "$C" || fail "Making the compile container failed."
wait "$I" || fail "Making the image container failed."

# Fingerprints: the OS files (here, on this computer) and, after compiling, the app.
sum() { if command -v sha256sum >/dev/null; then sha256sum; else shasum -a 256; fi; }
OS_SUM=$(find os/build.sh os/config os/brand -type f | LC_ALL=C sort | xargs cat | sum | cut -c1-16)
ISO=vm/zcenery-live-amd64.iso
OLD=$(cat vm/.stamp 2>/dev/null || true)
mkdir -p vm
os_same() { [ -f "$ISO" ] && grep -qx "os $OS_SUM" <<<"$OLD"; }

# 1. When the OS changed: a new OS image (D73: without the app, which sits next to the OS on the
#    stick) in the background, while the app compiles. Both use every core they get.
OS_PID=
if ! os_same; then
  echo "The OS changed: building a new OS image at the same time (log: vm/os-build.log) ..."
  rm -rf vm/os-only vm/.stamp
  "$DOCKER" run --rm --privileged --platform linux/amd64 -v "$REPO":/src -w /src \
    -v zcenery-lb:/work$LB_OPTS -e WORK=/work -e OUT=/src/vm/os-only zcenery-image os/build.sh /dev/null \
    > vm/os-build.log 2>&1 &
  OS_PID=$!
fi

# 2. The app, at this computer's own speed, on all cores; cargo only compiles what changed.
#    With it the wing's firmware (D193), which sits next to the app on the stick.
APP=$("$DOCKER" run --rm -v "$REPO":/src -w /src \
  -v zcenery-cargo:/usr/local/cargo/registry -v zcenery-cargo-target:/target \
  -e CARGO_TARGET_DIR=/target -e ZCENERY_BUILD="$BUILD" zcenery-compile sh -c "
    cargo build --release --locked -j \$(nproc) -p lc-app --target $TARGET >&2 &&
    sh os/wing-firmware.sh /target/wing >&2 &&
    cat $BIN /target/wing/*.bin | sha256sum | cut -c1-16") || { [ -z "$OS_PID" ] || kill "$OS_PID" 2>/dev/null; fail "Compiling the app or the wing firmware failed."; }
if [ -n "$OS_PID" ]; then
  echo "App ready; waiting for the OS image ..."
  wait "$OS_PID" || { tail -n 30 vm/os-build.log >&2; fail "Building the OS image failed: see vm/os-build.log."; }
fi
STAMP=$(printf 'os %s\napp %s' "$OS_SUM" "$APP")

# 3. The app into the image (seconds): into the new OS image, or into the last image when only the
#    app changed. Nothing changed: the last image again.
if [ "$STAMP" = "$OLD" ] && [ -f "$ISO" ]; then
  echo "Nothing changed since the last image: using it again."
else
  BASE=$ISO
  [ -z "$OS_PID" ] || BASE=vm/os-only/zcenery-live-amd64.iso
  echo "Putting the app into the image ..."
  rm -f vm/.stamp vm/.new.iso
  # An image made before keeps last time's wing firmware: take it out first.
  "$DOCKER" run --rm -v "$REPO":/src -w /src -v zcenery-cargo-target:/target zcenery-compile sh -c '
    old=; [ -z "$(xorriso -indev "$1" -lsd /zcenery/wing 2>/dev/null)" ] || old="-rm_r /zcenery/wing --"
    xorriso -indev "$1" -outdev vm/.new.iso -boot_image any replay \
      -map "$2" /zcenery/zcenery -chmod 0755 /zcenery/zcenery -- $old \
      -map /target/wing /zcenery/wing >/dev/null 2>&1' sh "$BASE" "$BIN" \
    || fail "Putting the app into the image failed. Remove vm/ and run this again for a whole new image."
  mv -f vm/.new.iso "$ISO"
  rm -rf vm/os-only
  echo "$STAMP" > vm/.stamp
fi
# 4. Every stick gets a Zcenery partition with a "shows" folder for .zhow show files (D79).
"$DOCKER" run --rm -v "$REPO":/src -w /src zcenery-compile sh os/data-part.sh "$ISO"
cp os/mac/start-zcenery.command vm/
echo "✓ Ready in vm/: zcenery-live-amd64.iso and start-zcenery.command"
