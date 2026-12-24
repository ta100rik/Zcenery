#!/bin/bash
# One command to update the live website from this computer (make deploy, or bash infra/deploy.sh in Git Bash):
#   1. builds the site image from the committed code with Docker or Podman (no ghcr.io, no token),
#   2. sends it to the server over SSH and restarts the site (SEND_IMAGE=1 infra/up.sh),
#   3. checks that the site answers, and stops with an error if it doesn't.
# Needs what infra/up.sh needs (infra/terraform/terraform.tfvars, the state, SSH key).
set -euo pipefail
cd "$(dirname "$0")/.."
git diff --quiet HEAD -- apps infra data docs || { echo "✗ commit or stash your changes first: the site is built from what's committed" >&2; exit 1; }
IMAGE="${IMAGE:-ghcr.io/ta100rik/zcenery-site}"; TAG="${TAG:-main}"
if command -v docker >/dev/null && docker info >/dev/null 2>&1; then CLI=docker; elif command -v podman >/dev/null; then CLI=podman
else echo "✗ neither Docker nor Podman works here" >&2; exit 1; fi

echo "› Building the site ($CLI, commit $(git rev-parse --short HEAD))"
"$CLI" build -q --platform linux/amd64 --build-arg "VERSION=$(git rev-parse --short HEAD)" -f apps/server/Dockerfile -t "$IMAGE:$TAG" . >/dev/null

IMAGE="$IMAGE" TAG="$TAG" SEND_IMAGE=1 bash infra/up.sh

HOST=$(terraform -chdir=infra/terraform output -raw host)
echo "› Checking https://$HOST/"
for i in $(seq 1 12); do
  if curl -fsS --max-time 10 "https://$HOST/api/health" >/dev/null && curl -fsS --max-time 10 -o /dev/null "https://$HOST/"; then
    echo "✓ live and answering: https://$HOST/"; exit 0
  fi
  sleep 5
done
echo "✗ the site doesn't answer after a minute: kubectl -n zcenery logs deploy/site (KUBECONFIG=infra/kubeconfig)" >&2; exit 1
