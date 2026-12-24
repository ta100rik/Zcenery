#!/bin/bash
# Puts the Mollie key into the cluster (secret "orders") for apps/server/src/orders.ts, then restarts the site.
# Reads MOLLIE_KEY from ~/.zcenery-orders.env (or ORDERS_ENV); prints no secrets.
# Default namespace is the test copy (zcenery-test), which only takes a Mollie TEST key (test_...).
# MOLLIE_KEY: Mollie dashboard › Developers › API keys. The mails need infra/mail-secret.sh.
set -euo pipefail
cd "$(dirname "$0")"
export KUBECONFIG="$PWD/kubeconfig"
NS="${NS:-zcenery-test}"
ENV_FILE="${ORDERS_ENV:-$HOME/.zcenery-orders.env}"
# shellcheck disable=SC1090
set -a; . <(tr -d '\r' < "$ENV_FILE"); set +a
: "${MOLLIE_KEY:?missing in $ENV_FILE}"
case "$MOLLIE_KEY" in *PASTE-HERE*) echo "✗ $ENV_FILE still has PASTE-HERE" >&2; exit 1;; esac
if [ "$NS" = zcenery-test ] && [[ "$MOLLIE_KEY" != test_* ]]; then echo "✗ the test copy takes only a Mollie test key (test_...)" >&2; exit 1; fi
kubectl -n "$NS" create secret generic orders \
  --from-literal=mollie-key="$MOLLIE_KEY" \
  --dry-run=client -o yaml | kubectl apply -f - >/dev/null
echo "✓ secret orders in $NS"
kubectl -n "$NS" rollout restart deployment/site
kubectl -n "$NS" rollout status deployment/site --timeout=3m
