#!/bin/bash
# Puts the site's sending mailbox into the cluster (secret "mail") for apps/server/src/mail.ts, then restarts the
# site. With it the site mails info@ when a library file is reported or hidden; order mails use it too once ordering opens.
# Reads SMTP_USER and SMTP_PASS from ~/.zcenery-mail.env (or MAIL_ENV); prints no secrets.
# Make the file once in Notepad, two lines, the password between single quotes:
#   SMTP_USER=site@zcenery.nl
#   SMTP_PASS='...'
# Default namespace is the live site; the test copy: NS=zcenery-test bash infra/mail-secret.sh
set -euo pipefail
cd "$(dirname "$0")"
export KUBECONFIG="$PWD/kubeconfig"
NS="${NS:-zcenery}"
ENV_FILE="${MAIL_ENV:-$HOME/.zcenery-mail.env}"
[ -f "$ENV_FILE" ] || { echo "✗ make $ENV_FILE first (SMTP_USER=... and SMTP_PASS='...')" >&2; exit 1; }
# shellcheck disable=SC1090
set -a; . <(tr -d '\r' < "$ENV_FILE"); set +a
: "${SMTP_USER:?missing in $ENV_FILE}" "${SMTP_PASS:?missing in $ENV_FILE}"
kubectl -n "$NS" create secret generic mail \
  --from-literal=smtp-user="$SMTP_USER" \
  --from-literal=smtp-pass="$SMTP_PASS" \
  --dry-run=client -o yaml | kubectl apply -f - >/dev/null
echo "✓ secret mail in $NS"
kubectl -n "$NS" rollout restart deployment/site
kubectl -n "$NS" rollout status deployment/site --timeout=3m
