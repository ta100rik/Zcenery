#!/bin/bash
# Builds (or updates) the Zcenery demo on Hetzner Cloud: two servers with k3s, then the website on it.
# Run it again at any time: it changes only what differs, and restarts the site on the newest image.
#   needs: terraform, kubectl, ssh, openssl; infra/terraform/terraform.tfvars (see the .example)
#   env:   GHCR_USER, GHCR_TOKEN  a GitHub account and a token with read:packages, to pull the private image
#          BUILD_ON_SERVER=1  instead: build the image on the first server (no Docker here, no ghcr.io, no GitHub
#                             Actions); it sends the committed code (git archive HEAD) and pins the site to that server
#          SEND_IMAGE=1  instead: send the image built here (bash infra/image.sh, Docker or Podman) to the first
#                        server over SSH; no GitHub token ends up on the servers
set -euo pipefail
cd "$(dirname "$0")"
DIR=$(pwd)
TF="terraform -chdir=$DIR/terraform"
export KUBECONFIG="$DIR/kubeconfig"
SSH=(ssh -o UserKnownHostsFile="$DIR/.known_hosts" -o StrictHostKeyChecking=accept-new -o ConnectTimeout=5)

for t in terraform kubectl ssh openssl; do
  command -v "$t" >/dev/null || { echo "✗ $t is not installed" >&2; exit 1; }
done
[ -f terraform/terraform.tfvars ] || { echo "✗ copy infra/terraform/terraform.tfvars.example to terraform.tfvars and fill it in" >&2; exit 1; }

echo "› Servers (Terraform)"
$TF init -input=false -upgrade >/dev/null
$TF apply -input=false -auto-approve
IP=$($TF output -raw server_ip)
HOST=$($TF output -raw host)

echo "› Waiting for k3s on $IP (the first time takes 2–4 minutes)"
until "${SSH[@]}" "root@$IP" test -f /etc/rancher/k3s/k3s.yaml 2>/dev/null; do sleep 10; done
"${SSH[@]}" "root@$IP" cat /etc/rancher/k3s/k3s.yaml | sed "s/127.0.0.1/$IP/" > "$KUBECONFIG"
chmod 600 "$KUBECONFIG"
until [ "$(kubectl get nodes --no-headers 2>/dev/null | grep -c ' Ready')" -ge 2 ]; do sleep 5; done
kubectl get nodes -o wide
# Servers made before 20 Dec lack this in their Traefik config: keep the visitor's address.
"${SSH[@]}" "root@$IP" 'f=/var/lib/rancher/k3s/server/manifests/traefik-config.yaml
  grep -q externalTrafficPolicy "$f" || printf "    service:\n      spec:\n        externalTrafficPolicy: Local\n" >> "$f"'
until kubectl get crd ingressroutes.traefik.io >/dev/null 2>&1; do sleep 5; done

# Security updates every night on both nodes; a reboot when one needs it, the worker first
# (04:00 UTC) and the server, which runs the site, after it (04:30 UTC): a minute or two offline.
AGENT_IP=$($TF output -raw agent_ip)
for node in "$AGENT_IP:04:00" "$IP:04:30"; do
  "${SSH[@]}" "root@${node%%:*}" "REBOOT_AT=${node#*:} sh -s" <<'UPD'
set -e
command -v unattended-upgrade >/dev/null || { apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq unattended-upgrades >/dev/null; }
printf 'APT::Periodic::Update-Package-Lists "1";\nAPT::Periodic::Unattended-Upgrade "1";\n' > /etc/apt/apt.conf.d/20auto-upgrades
printf 'Unattended-Upgrade::Automatic-Reboot "true";\nUnattended-Upgrade::Automatic-Reboot-Time "%s";\n' "$REBOOT_AT" > /etc/apt/apt.conf.d/52zcenery-reboot
UPD
done
echo "  security updates on, reboots at 04:00/04:30 UTC when needed"

if [ "${BUILD_ON_SERVER:-}" = 1 ]; then
  echo "› Building the image on $IP (the first time installs Docker there and takes a few minutes)"
  git -C "$DIR/.." archive --format=tar HEAD apps/server apps/web/site docs/marketing/legal/library-rules.md data/examples | "${SSH[@]}" "root@$IP" \
    'rm -rf /root/zcenery-src && mkdir -p /root/zcenery-src && tar -x -C /root/zcenery-src'
  "${SSH[@]}" "root@$IP" 'set -e
    # Docker must not touch iptables: its rules (FORWARD DROP) would break k3s pod traffic between the nodes.
    # So it builds on the host network, which needs no Docker NAT.
    if ! command -v docker >/dev/null; then
      mkdir -p /etc/docker && echo "{\"iptables\": false, \"bridge\": \"none\"}" > /etc/docker/daemon.json
      apt-get update -qq && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq docker.io >/dev/null
    fi
    cd /root/zcenery-src && DOCKER_BUILDKIT=0 docker build -q --network host -t zcenery-site:local -f apps/server/Dockerfile .
    docker save zcenery-site:local | k3s ctr images import - >/dev/null && echo "  image zcenery-site:local imported into k3s"'
fi

if [ "${SEND_IMAGE:-}" = 1 ]; then
  SRC="${IMAGE:-ghcr.io/ta100rik/zcenery-site}:${TAG:-main}"
  if command -v docker >/dev/null && docker info >/dev/null 2>&1; then CLI=docker; else CLI=podman; fi
  echo "› Sending $SRC ($CLI) to $IP"
  "$CLI" tag "$SRC" docker.io/library/zcenery-site:local # full name: Podman would add localhost/
  "$CLI" save docker.io/library/zcenery-site:local | "${SSH[@]}" "root@$IP" 'k3s ctr images import - >/dev/null && echo "  image zcenery-site:local imported into k3s"'
fi

echo "› The website"
kubectl apply -k k8s
kubectl -n zcenery delete middleware.traefik.io/demo-auth secret/demo-auth --ignore-not-found >/dev/null # the old login
if [ "${BUILD_ON_SERVER:-}" = 1 ] || [ "${SEND_IMAGE:-}" = 1 ]; then
  # The image exists only on the first server: run the site there and never pull.
  kubectl -n zcenery patch deployment site --type=json -p='[
    {"op":"replace","path":"/spec/template/spec/containers/0/image","value":"docker.io/library/zcenery-site:local"},
    {"op":"replace","path":"/spec/template/spec/containers/0/imagePullPolicy","value":"Never"},
    {"op":"add","path":"/spec/template/spec/nodeSelector","value":{"node-role.kubernetes.io/control-plane":"true"}}]'
elif [ -n "${GHCR_TOKEN:-}" ]; then
  kubectl -n zcenery create secret docker-registry ghcr --docker-server=ghcr.io \
    --docker-username="${GHCR_USER:?set GHCR_USER too}" --docker-password="$GHCR_TOKEN" \
    --dry-run=client -o yaml | kubectl apply -f -
elif ! kubectl -n zcenery get secret ghcr >/dev/null 2>&1; then
  echo "✗ set GHCR_USER and GHCR_TOKEN (read:packages) once, so the cluster can pull the image" >&2; exit 1
fi
bash ingress.sh
kubectl -n zcenery rollout restart deployment/site
kubectl -n zcenery rollout status deployment/site --timeout=5m

echo
echo "✓ https://$HOST/   (the certificate can take a minute the first time)"
echo "  kubectl: export KUBECONFIG=$KUBECONFIG"
