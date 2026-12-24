#!/bin/bash
# Publishes a new download (D110): builds the image and puts it, with the Studio Windows
# installer (D223), on a GitHub Release, which the
# website's and the README's download links point to. Runs on your own computer
#   bash os/release.sh        (or: make release)
# and by itself on GitHub after every push to main that changes the app or the OS
# (.github/workflows/release.yml), so the website always has the newest image.
# Needs Docker (as for make iso), the GitHub CLI, logged in (gh auth login), and the release
# key (only on Zyad's build PC): every release carries a studio.json signed with it.
# The asset names stay the same in every release, so ".../releases/latest/download/<name>"
# always gives the newest image.
set -euo pipefail
# Downloads live in a separate public repo, so this one holds only the source code.
RELEASE_REPO="${RELEASE_REPO:-ta100rik/zcenery-releases}"

REPO=$(cd "$(dirname "$0")/.." && pwd)
cd "$REPO"
fail() { echo "✗ $1" >&2; exit 1; }

command -v gh >/dev/null || fail "Publishing needs the GitHub CLI: https://cli.github.com, then gh auth login."
gh auth status >/dev/null 2>&1 || fail "Log in to GitHub first: gh auth login."
git diff --quiet HEAD || fail "Commit your changes first: a download is always one exact commit."
[ "$(git rev-parse --abbrev-ref HEAD)" = main ] || fail "Switch to main first (git checkout main): downloads come from main."
git fetch -q origin main
[ "$(git rev-parse HEAD)" = "$(git rev-parse origin/main)" ] || fail "Push main first (or pull): this commit is not the one on GitHub."

# Windows builds the Studio installer directly (docs/studio.md); STUDIO_DIR is the checkout it was
# built in, when that is another one than this (Windows builds in its own folder, this runs in WSL).
STUDIO_DIR="${STUDIO_DIR:-$REPO}"
# (safe.directory: in WSL a Windows folder belongs to another user, which git refuses otherwise.)
[ "$(git -c safe.directory='*' -C "$STUDIO_DIR" rev-parse HEAD)" = "$(git rev-parse HEAD)" ] || fail "$STUDIO_DIR is on another commit than this folder: update it and build the installer there again."
VERSION=$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$VERSION" ] || fail "Could not read the version from Cargo.toml."
# The website's "Download Studio for Windows" button (D223) points to
# .../releases/latest/download/zcenery-studio-setup.exe, so every release must carry it.
STUDIO_EXE="$STUDIO_DIR/target/studio/zcenery-studio_${VERSION}_x64-setup.exe"
[ -f "$STUDIO_EXE" ] || fail "No Studio $VERSION installer at $STUDIO_EXE: build it on Windows first (cargo packager -p lc-studio --release -f nsis), and set STUDIO_DIR to that folder. Without it the website's Studio button gives a 404."
[ "$(stat -c %Y "$STUDIO_EXE")" -gt "$(git log -1 --format=%ct)" ] || fail "The installer in $STUDIO_DIR is older than this commit: build it again (cargo packager -p lc-studio --release -f nsis)."

# Studio finds its updates in a signed studio.json on the newest release (SCRUM-26). It is
# signed with Zyad's release key, which lives only on his build PC (made once with
# zcenery-studio --release-key), so releases are made there.
KEY="${ZCENERY_RELEASE_DIR:-$HOME/.zcenery-release}"
[ -d "$KEY" ] && [ -n "$(ls -A "$KEY" 2>/dev/null)" ] || fail "No release key in $KEY. Releases are signed on Zyad's build PC, where the key lives (made once with zcenery-studio --release-key). Run this there."
STUDIO="$STUDIO_DIR/target/release/zcenery-studio.exe"
[ -x "$STUDIO" ] || fail "No $STUDIO to sign the release with: building the installer makes it."
# Studio only offers a version newer than its own, so each release needs a higher version.
LIVE=$(curl -fsL "https://github.com/$RELEASE_REPO/releases/latest/download/studio.json" 2>/dev/null \
  | sed -n 's/.*"version": *"\([^"]*\)".*/\1/p' | head -n 1 || true)
LIVE="${LIVE:-0.1.0}"
[ "$LIVE" != "$VERSION" ] && [ "$(printf '%s\n%s\n' "$LIVE" "$VERSION" | sort -V | tail -n 1)" = "$VERSION" ] \
  || fail "Studio $VERSION is not newer than $LIVE, so nobody would be offered it: raise version in Cargo.toml, rebuild the Windows installer, then run this again."

bash os/build-iso.sh
cp "$STUDIO_EXE" vm/zcenery-studio-setup.exe

ISO=vm/zcenery-live-amd64.iso
SIZE=$(wc -c <"$ISO")
[ "$SIZE" -lt 2147483648 ] || fail "The image is over 2 GB, GitHub's limit for one file."
if command -v sha256sum >/dev/null; then SUM="sha256sum"; else SUM="shasum -a 256"; fi
# The Raspberry Pi 5 image (D182), when one of this exact commit is there (make pi first).
# Studio's SD card maker downloads it as zcenery-live-pi5-arm64.img.gz and checks it against
# SHA256SUMS (the hash of the .gz). Build it on Linux: from a Windows folder file modes differ.
PI_GZ=""
if [ -f vm/zcenery-pi5-arm64.img ]; then
  if [ "$(cat vm/zcenery-pi5-arm64.build 2>/dev/null)" = "$(git rev-parse --short HEAD)" ]; then
    echo "Packing the Pi image ..."
    if command -v pigz >/dev/null; then GZ=pigz; else GZ=gzip; fi
    $GZ -9 -c vm/zcenery-pi5-arm64.img > vm/zcenery-live-pi5-arm64.img.gz
    [ "$(wc -c <vm/zcenery-live-pi5-arm64.img.gz)" -lt 2147483648 ] || fail "The packed Pi image is over 2 GB, GitHub's limit for one file."
    PI_GZ=zcenery-live-pi5-arm64.img.gz
  else
    echo "! vm/zcenery-pi5-arm64.img is not of this commit: this release goes out without the Pi image (run make pi, then this again)." >&2
  fi
fi
(cd vm && $SUM zcenery-live-amd64.iso start-zcenery.command zcenery-studio-setup.exe $PI_GZ > SHA256SUMS)

COMMIT=$(git rev-parse --short HEAD)
WHEN=$(git log -1 --format=%cd --date=format:%Y%m%d-%H%M)
TAG="build-$WHEN"
NOTES="Zcenery build $WHEN ($COMMIT): the console software as one live image.

1. Download zcenery-live-amd64.iso.
2. Write it to a USB stick with balenaEtcher, Rufus (DD mode) or dd.
3. Start a 64-bit Intel or AMD laptop from the stick (its boot menu key is often F12, F9 or Esc).

Zcenery Studio for Windows, to prepare shows: zcenery-studio-setup.exe (unsigned test build).
Put your .zhow show files in the stick's shows folder. Try it in VirtualBox on a Mac with start-zcenery.command.
Raspberry Pi 5: make the SD card with Zcenery Studio (or unpack zcenery-live-pi5-arm64.img.gz, if it's there, and write it with Raspberry Pi Imager).
Check the download with SHA256SUMS. Early test version: please report what doesn't work."

# The signed Studio release list, pointing at this release's fixed-name installer.
NOTES_FILE="${RELEASE_NOTES:-}"
if [ -z "$NOTES_FILE" ]; then
  NOTES_FILE=vm/.build-name.txt
  echo "Zcenery build $WHEN ($COMMIT)" > "$NOTES_FILE"
fi
bash os/sign-studio.sh "$STUDIO" "$VERSION" \
  "https://github.com/$RELEASE_REPO/releases/download/$TAG" "$NOTES_FILE" vm/zcenery-studio-setup.exe

if gh release view "$TAG" -R "$RELEASE_REPO" >/dev/null 2>&1; then
  echo "Release $TAG exists: replacing its files ..."
  gh release upload -R "$RELEASE_REPO" "$TAG" "$ISO" vm/start-zcenery.command vm/zcenery-studio-setup.exe vm/studio.json vm/SHA256SUMS ${PI_GZ:+vm/$PI_GZ} --clobber
else
  gh release create -R "$RELEASE_REPO" "$TAG" "$ISO" vm/start-zcenery.command vm/zcenery-studio-setup.exe vm/studio.json vm/SHA256SUMS ${PI_GZ:+vm/$PI_GZ} \
    --title "Zcenery $WHEN" --notes "$NOTES" --latest
fi
echo "✓ Published $TAG ($((SIZE / 1048576)) MB). The website's Download buttons now give this image and Studio."
