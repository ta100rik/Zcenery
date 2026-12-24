#!/bin/bash
# Turns on "Continue with Google" (apps/server/src/sso.ts): puts Google's client ID and secret into the cluster
# (secret "sso"), then restarts the site. Prints no secrets.
# Reads GOOGLE_CLIENT_ID and GOOGLE_CLIENT_SECRET from ~/.zcenery-sso.env (or SSO_ENV).
# Make the file once in Notepad, two lines, the secret between single quotes:
#   GOOGLE_CLIENT_ID=....apps.googleusercontent.com
#   GOOGLE_CLIENT_SECRET='...'
# Both come from console.cloud.google.com › Google Auth Platform › Clients › a client of type "Web application"
# with this authorised redirect URI: https://zcenery.nl/api/sign-in/google/back
# Default namespace is the live site; the test copy: NS=zcenery-test bash infra/sso-secret.sh
# Off again: kubectl -n zcenery delete secret sso, then a restart. Accounts made with Google can't sign in until it is back on.
set -euo pipefail
cd "$(dirname "$0")"
export KUBECONFIG="$PWD/kubeconfig"
NS="${NS:-zcenery}"
ENV_FILE="${SSO_ENV:-$HOME/.zcenery-sso.env}"
[ -f "$ENV_FILE" ] || { echo "✗ make $ENV_FILE first (GOOGLE_CLIENT_ID=... and GOOGLE_CLIENT_SECRET='...')" >&2; exit 1; }
# shellcheck disable=SC1090
set -a; . <(tr -d '\r' < "$ENV_FILE"); set +a
: "${GOOGLE_CLIENT_ID:?missing in $ENV_FILE}" "${GOOGLE_CLIENT_SECRET:?missing in $ENV_FILE}"
case "$GOOGLE_CLIENT_ID" in *.apps.googleusercontent.com) ;; *) echo "✗ GOOGLE_CLIENT_ID should end in .apps.googleusercontent.com" >&2; exit 1;; esac
kubectl -n "$NS" create secret generic sso \
  --from-literal=google-client-id="$GOOGLE_CLIENT_ID" \
  --from-literal=google-client-secret="$GOOGLE_CLIENT_SECRET" \
  --dry-run=client -o yaml | kubectl apply -f - >/dev/null
echo "✓ secret sso in $NS"
kubectl -n "$NS" rollout restart deployment/site
kubectl -n "$NS" rollout status deployment/site --timeout=3m
