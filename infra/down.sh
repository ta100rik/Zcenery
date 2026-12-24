#!/bin/bash
# Removes the whole demo from Hetzner (servers, IP, network), so it costs nothing any more.
# The library goes with it: infra/backup.sh keeps a copy first.
set -euo pipefail
cd "$(dirname "$0")"
read -r -p "Back up the library first and then delete the demo? [y/N] " yes
[ "$yes" = y ] || exit 1
[ -f kubeconfig ] && bash backup.sh || echo "  (no cluster to back up)"
terraform -chdir=terraform destroy -auto-approve
rm -f kubeconfig .known_hosts
