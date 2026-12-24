#!/bin/bash
# Puts the R2 backup keys into the cluster (secret r2-backup) for the nightly library-backup job.
# Reads R2_ACCESS_KEY_ID / R2_SECRET_ACCESS_KEY from ~/.zcenery-r2.env (or R2_ENV); prints no secrets.
# Then applies k8s/backup-cronjob.yaml and runs one backup right away as a test.
set -euo pipefail
cd "$(dirname "$0")"
export KUBECONFIG="$PWD/kubeconfig"
ENV_FILE="${R2_ENV:-$HOME/.zcenery-r2.env}"
# shellcheck disable=SC1090
set -a; . <(tr -d '\r' < "$ENV_FILE"); set +a
: "${R2_ACCESS_KEY_ID:?missing in $ENV_FILE}" "${R2_SECRET_ACCESS_KEY:?missing in $ENV_FILE}"
case "$R2_ACCESS_KEY_ID$R2_SECRET_ACCESS_KEY" in *PASTE-HERE*) echo "✗ $ENV_FILE still has PASTE-HERE" >&2; exit 1;; esac
ACCOUNT=$(sed -n 's/^cloudflare_account_id *= *"\(.*\)"/\1/p' company/terraform.tfvars)
: "${ACCOUNT:?cloudflare_account_id not found in company/terraform.tfvars}"
kubectl -n zcenery create secret generic r2-backup \
  --from-literal=endpoint="https://$ACCOUNT.r2.cloudflarestorage.com" \
  --from-literal=access-key-id="$R2_ACCESS_KEY_ID" \
  --from-literal=secret-access-key="$R2_SECRET_ACCESS_KEY" \
  --dry-run=client -o yaml | kubectl apply -f - >/dev/null
echo "✓ secret r2-backup"
kubectl apply -f k8s/backup-cronjob.yaml
JOB="library-backup-test-$(date +%s)"
kubectl -n zcenery create job "$JOB" --from=cronjob/library-backup
kubectl -n zcenery wait --for=condition=complete "job/$JOB" --timeout=3m
kubectl -n zcenery logs "job/$JOB"
