#!/bin/bash
# Points the live site's web addresses at the cluster: https://<host>/ from infra/terraform
# (the domain, or <ip>.sslip.io). With a domain, www.<domain> and the old <ip>.sslip.io
# redirect to it (k8s/redirects.yaml). Run by up.sh; run it alone after changing `domain`.
set -euo pipefail
cd "$(dirname "$0")"
export KUBECONFIG="$PWD/kubeconfig"
HOST=$(terraform -chdir=terraform output -raw host)
OLDHOST="$(terraform -chdir=terraform output -raw server_ip).sslip.io"
sed "s/HOST/$HOST/g" k8s/ingress.yaml | kubectl apply -f -
if [ "$HOST" != "$OLDHOST" ]; then
  sed -e "s/OLDHOST/$OLDHOST/g" -e "s/HOST/$HOST/g" k8s/redirects.yaml | kubectl apply -f -
else
  kubectl -n zcenery delete ingressroute.traefik.io/site-redirects ingressroute.traefik.io/site-redirects-http \
    middleware.traefik.io/to-main-host --ignore-not-found >/dev/null
fi
echo "✓ https://$HOST/"
