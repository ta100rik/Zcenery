#!/bin/bash
# Copies the demo's library (accounts and shared files) to infra/backups/, before a rebuild.
# With R2_ENDPOINT, R2_ACCESS_KEY_ID and R2_SECRET_ACCESS_KEY set (infra/company), it also
# uploads the copy to the zcenery-backups bucket, so a copy exists off this computer and off the server.
set -euo pipefail
cd "$(dirname "$0")"
export KUBECONFIG="$PWD/kubeconfig"
mkdir -p backups
NAME="library-$(date +%Y%m%d-%H%M%S).tgz"
OUT="backups/$NAME"
kubectl -n zcenery exec deploy/site -- tar -czf - -C /data/library . > "$OUT"
echo "✓ $OUT"
if [ -n "${R2_ENDPOINT:-}" ]; then
  : "${R2_ACCESS_KEY_ID:?set R2_ACCESS_KEY_ID}" "${R2_SECRET_ACCESS_KEY:?set R2_SECRET_ACCESS_KEY}"
  # curl signs the S3 request itself (curl 7.75+), so no AWS tools are needed.
  curl -fsS --aws-sigv4 "aws:amz:auto:s3" --user "$R2_ACCESS_KEY_ID:$R2_SECRET_ACCESS_KEY" \
    -T "$OUT" "${R2_ENDPOINT%/}/${R2_BUCKET:-zcenery-backups}/$NAME"
  echo "✓ uploaded to R2: ${R2_BUCKET:-zcenery-backups}/$NAME"
fi
# Put it back: kubectl -n zcenery exec -i deploy/site -- tar -xzf - -C /data/library < "$OUT"
