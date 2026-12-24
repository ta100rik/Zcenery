#!/bin/bash
# Builds and tests the console image for a release:
#   bash os/release-build.sh      (or: make release-build), then publish with os/release.sh.
# The Windows Studio installer is not made here: Windows builds it directly (docs/studio.md).
# - The console image reuses the last OS image when os/ didn't change (keep this checkout and its
#   vm/ folder between releases: a fresh clone rebuilds the OS, ~8-10 min).
# - The boot test goes on once the app has drawn its screen (PR 202); QEMU is baked into its
#   container, built once.
# Needs Docker or Podman. Results: vm/zcenery-live-amd64.iso, vm/start-zcenery.command and
# vm/boot-test/.
set -euo pipefail
REPO=$(cd "$(dirname "$0")/.." && pwd)
cd "$REPO"
fail() { echo "✗ $1" >&2; exit 1; }
if command -v docker >/dev/null; then DOCKER=docker
elif command -v nerdctl >/dev/null; then DOCKER=nerdctl
elif command -v podman >/dev/null; then DOCKER=podman
else fail "Building needs Docker Desktop, Rancher Desktop or Podman."; fi
T0=$(date +%s); took() { echo "  [$(( $(date +%s) - T0 ))s] $1"; }

"$DOCKER" build -q --target boottest -t zcenery-boottest os >/dev/null & Q=$!

# Cargo only compiles what changed; the OS image is only built when os/ changed.
bash os/build-iso.sh || { kill "$Q" 2>/dev/null; fail "Building the console image failed."; }
took "console image ready"

wait "$Q" || fail "Making the boot test container failed."
"$DOCKER" run --rm -v "$REPO":/src -w /src -e WAIT="${WAIT:-420}" zcenery-boottest \
  bash os/boot-test.sh vm/zcenery-live-amd64.iso || fail "The boot test failed: see vm/boot-test/."
took "boot test passed"
echo "✓ Console image ready in $(( $(date +%s) - T0 ))s. Publish it with os/release.sh."
