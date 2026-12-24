#!/bin/bash
# Builds the website image on this computer and pushes it to ghcr.io (no GitHub Actions needed).
# Uses Docker (buildx) or, if Docker isn't there, Podman. Log in once with a GitHub token with write:packages:
#   echo <token> | docker login ghcr.io -u <github name> --password-stdin     (or: podman login ghcr.io ...)
set -euo pipefail
cd "$(dirname "$0")/.."
IMAGE="${IMAGE:-ghcr.io/ta100rik/zcenery-site}"
TAG="${TAG:-main}"
SHA="$(git rev-parse --short HEAD)"
# The servers are x86 (cx23), so build for amd64 also on an Apple-silicon Mac.
if command -v docker >/dev/null && docker info >/dev/null 2>&1; then
  docker buildx build --platform linux/amd64 --build-arg "VERSION=$SHA" -f apps/server/Dockerfile \
    -t "$IMAGE:$TAG" -t "$IMAGE:$SHA" --push .
elif command -v podman >/dev/null; then
  podman build --platform linux/amd64 --build-arg "VERSION=$SHA" -f apps/server/Dockerfile -t "$IMAGE:$TAG" -t "$IMAGE:$SHA" .
  podman push "$IMAGE:$TAG"
  podman push "$IMAGE:$SHA"
else
  echo "✗ neither Docker nor Podman works here; or use BUILD_ON_SERVER=1 bash infra/up.sh" >&2; exit 1
fi
echo "✓ pushed $IMAGE:$TAG ($SHA); run 'make demo' to put it on the cluster"
