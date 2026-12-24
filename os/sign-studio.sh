#!/bin/bash
# Signs the list Studio finds its updates in (SCRUM-26): writes studio.json next to the installer.
#   bash os/sign-studio.sh STUDIO VERSION BASE_URL NOTES_FILE INSTALLER
# STUDIO is a built zcenery-studio, or zcenery-studio.exe (also from WSL). The release key is in
# ZCENERY_RELEASE_DIR, else in ~/.zcenery-release. os/release.sh runs this.
set -euo pipefail
fail() { echo "✗ $1" >&2; exit 1; }
[ $# = 5 ] || fail "Usage: sign-studio.sh STUDIO VERSION BASE_URL NOTES_FILE INSTALLER"
STUDIO=$(realpath "$1") VERSION=$2 BASE_URL=$3 NOTES_FILE=$4 INSTALLER=$5
KEY=$(realpath "${ZCENERY_RELEASE_DIR:-$HOME/.zcenery-release}")

# A Windows program can't reach WSL's own folders, so the signing happens in a folder next to
# STUDIO, with file names only. WSL translates the key's folder for it (WSLENV, /p = a path).
OUT=$(dirname "$(realpath "$INSTALLER")")
WORK=$(mktemp -d -p "$(dirname "$STUDIO")" sign.XXXXXX)
trap 'rm -rf "$WORK"' EXIT
rm -f "$OUT/studio.json"
cp "$INSTALLER" "$WORK/"
cp "$NOTES_FILE" "$WORK/notes.txt"
cd "$WORK"
ZCENERY_RELEASE_DIR="$KEY" WSLENV="${WSLENV:+$WSLENV:}ZCENERY_RELEASE_DIR/p" \
  "$STUDIO" --release "$VERSION" "$BASE_URL" notes.txt "windows-x86_64=$(basename "$INSTALLER")" \
  || fail "Signing studio.json with the release key failed."
[ -s studio.json ] || fail "studio.json was not written: signing with the release key failed."
cp studio.json "$OUT/"
