#!/bin/bash
# Puts the committed code on the TEST copy of the website (make deploy-test, or bash infra/deploy-test.sh
# in Git Bash): https://test.<host>/, with its own empty library and hidden from search engines.
# Only touches the zcenery-test namespace: the live site and the servers stay as they are.
# Needs a running demo (make demo / make deploy once), Docker or Podman, kubectl and ssh.
set -euo pipefail
cd "$(dirname "$0")"
DIR=$(pwd)
export KUBECONFIG="$DIR/kubeconfig"
SSH=(ssh -o UserKnownHostsFile="$DIR/.known_hosts" -o StrictHostKeyChecking=accept-new -o ConnectTimeout=5)
[ -f kubeconfig ] || { echo "✗ no cluster yet: run make demo first" >&2; exit 1; }
IP=$(terraform -chdir="$DIR/terraform" output -raw server_ip)
HOST="test.$(terraform -chdir="$DIR/terraform" output -raw host)"
if command -v docker >/dev/null && docker info >/dev/null 2>&1; then CLI=docker; elif command -v podman >/dev/null; then CLI=podman
else echo "✗ neither Docker nor Podman works here" >&2; exit 1; fi

echo "› Building the test site ($CLI, commit $(git rev-parse --short HEAD)$(git diff --quiet HEAD -- ../apps || echo ', with uncommitted changes'))"
"$CLI" build -q --platform linux/amd64 --build-arg "VERSION=$(git rev-parse --short HEAD)" -f ../apps/server/Dockerfile -t docker.io/library/zcenery-site:test .. >/dev/null
echo "› Sending it to $IP"
"$CLI" save docker.io/library/zcenery-site:test | "${SSH[@]}" "root@$IP" 'k3s ctr images import - >/dev/null'

kubectl apply -k k8s-test >/dev/null
sed -e "s/HOST/$HOST/g" -e "s/namespace: zcenery$/namespace: zcenery-test/" k8s/ingress.yaml | kubectl apply -f - >/dev/null
kubectl -n zcenery-test rollout restart deployment/site >/dev/null
kubectl -n zcenery-test rollout status deployment/site --timeout=5m

echo "› Checking https://$HOST/ (the certificate can take a minute the first time)"
for i in $(seq 1 24); do
  curl -fsS --max-time 10 "https://$HOST/api/health" >/dev/null 2>&1 && { echo "✓ test copy: https://$HOST/"; exit 0; }
  sleep 5
done
echo "✗ the test copy doesn't answer after two minutes: kubectl -n zcenery-test logs deploy/site" >&2; exit 1
