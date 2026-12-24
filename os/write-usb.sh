#!/bin/bash
# Writes the Zcenery live image to a USB stick, on a Mac or on Linux (D71).
#
#   bash os/write-usb.sh                in the repo: builds the image here first (os/build-iso.sh),
#                                       then writes it. Needs no make and no Xcode.
#   bash write-usb.sh                   outside the repo: the newest zcenery-live-amd64*.iso
#                                       next to this file or in Downloads
#   bash write-usb.sh path/to/file.iso  this image
#
# Only USB / external disks are offered; with just one, it is picked for you. In the repo the image
# builds while you pick the stick and type its name; the password is asked once, up front.
# You type the disk's name to confirm.
# The stick is wiped: the Zcenery part with shows and logs is copied to your computer first.
set -euo pipefail

DIR=$(cd "$(dirname "$0")" && pwd)
OS=$(uname -s)
fail() { echo "✗ $1" >&2; exit 1; }

# ---- the image ----
IMG=${1:-}
REPO=$(cd "$DIR/.." && pwd)
if [ -z "$IMG" ] && [ -f "$REPO/os/build-iso.sh" ] && [ -f "$REPO/os/build.sh" ]; then
  # In the repo: build the image from this code, in the background while you pick the stick (D155).
  mkdir -p "$REPO/vm"
  LOG="$REPO/vm/build.log"
  echo "Building the image in the background (log: vm/build.log) ..."
  bash "$REPO/os/build-iso.sh" </dev/null >"$LOG" 2>&1 &
  BUILD_PID=$!
  IMG="$REPO/vm/zcenery-live-amd64.iso"
fi
stop() {
  [ -z "${BUILD_PID:-}" ] || { pkill -P "$BUILD_PID" 2>/dev/null; kill "$BUILD_PID" 2>/dev/null; } || true
  [ -z "${KEEPALIVE:-}" ] || kill "$KEEPALIVE" 2>/dev/null || true
}
trap stop EXIT
if [ -z "$IMG" ]; then
  IMG=$(ls -t "$DIR"/zcenery-live-amd64*.iso "$HOME"/Downloads/zcenery-live-amd64*.iso 2>/dev/null | head -1 || true)
fi
[ -n "${BUILD_PID:-}" ] || [ -f "$IMG" ] || fail "No image found. Run this from the repo (it builds one), or give the .iso as the first argument."
[ -n "${BUILD_PID:-}" ] || echo "Image: $(basename "$IMG") ($(du -h "$IMG" | cut -f1))"

# ---- the USB disks ----
find_disks() {
  DISKS=()
  NAMES=()
  if [ "$OS" = Darwin ]; then
    for d in $(diskutil list external physical 2>/dev/null | awk '/^\/dev\/disk/{print $1}'); do
      info=$(diskutil info "$d")
      name=$(echo "$info" | awk -F: '/Media Name/{sub(/^ +/,"",$2); print $2}')
      size=$(echo "$info" | awk -F'[:(]' '/Disk Size/{sub(/^ +/,"",$2); print $2}')
      DISKS+=("$d")
      NAMES+=("$d  ${size% }  $name")
    done
  else
    # The disk the computer runs from is never offered.
    rootdisk=$(lsblk -no PKNAME "$(findmnt -no SOURCE /)" 2>/dev/null || true)
    for name in $(lsblk -dpno NAME,TYPE | awk '$2=="disk"{print $1}'); do
      f() { lsblk -dno "$1" "$name" | sed 's/^ *//;s/ *$//'; }
      [ "$(f TRAN)" = usb ] || [ "$(f RM)" = 1 ] || continue
      [ "/dev/$rootdisk" = "$name" ] && continue
      DISKS+=("$name")
      NAMES+=("$name  $(f SIZE)  $(f MODEL)")
    done
  fi
}
find_disks
while [ ${#DISKS[@]} -eq 0 ]; do
  read -r -p "No USB stick found. Plug it in and press Enter. " _
  find_disks
done
echo
if [ ${#DISKS[@]} -eq 1 ]; then
  n=1 # only one USB disk: that is the one
else
  echo "USB disks:"
  for i in "${!DISKS[@]}"; do echo "  $((i + 1))) ${NAMES[$i]}"; done
  read -r -p "Which one? (number) " n
  if ! [[ "$n" =~ ^[0-9]+$ ]] || [ "$n" -lt 1 ] || [ "$n" -gt ${#DISKS[@]} ]; then fail "No such number."; fi
fi
DISK=${DISKS[$((n - 1))]}
echo
echo "Everything on $DISK will be erased:"
echo "  ${NAMES[$((n - 1))]}"
read -r -p "Type $(basename "$DISK") to go on: " ok
[ "$ok" = "$(basename "$DISK")" ] || fail "Stopped, nothing written."
# The password now, kept valid while the image builds, so the writing starts by itself.
sudo -v
while sleep 50; do sudo -n true 2>/dev/null || exit; done &
KEEPALIVE=$!

# ---- keep the shows and logs ----
if [ "$OS" = Darwin ]; then
  DATA=""
  # Zcenery, or ZCENERY on a stick made before D100.
  for v in /Volumes/Zcenery /Volumes/ZCENERY; do
    [ -z "$DATA" ] && [ -d "$v" ] && diskutil info "$v" | grep -q "Part of Whole: *$(basename "$DISK")\$" && DATA=$v
  done
else
  DATA=$(lsblk -lnpo LABEL,MOUNTPOINT "$DISK" | awk 'toupper($1)=="ZCENERY"{print $2}' | head -1)
fi
if [ -n "$DATA" ] && [ -d "$DATA" ]; then
  KEEP="$HOME/Zcenery-backup-$(date +%Y%m%d-%H%M%S)"
  echo "Copying shows and logs from the stick to $KEEP ..."
  mkdir -p "$KEEP"
  # Only Zcenery's own files: hidden folders a computer adds to every drive (macOS's
  # .Spotlight-V100, .fseventsd, .Trashes) can't be copied and aren't needed.
  for f in "$DATA"/*; do
    [ -e "$f" ] && { cp -R "$f" "$KEEP"/ || echo "  Could not copy $(basename "$f"), going on."; }
  done
fi

# ---- the image, when it was building ----
if [ -n "${BUILD_PID:-}" ]; then
  echo "Waiting for the image (log: vm/build.log) ..."
  if ! wait "$BUILD_PID"; then BUILD_PID=; tail -n 30 "$LOG" >&2; fail "Building the image failed, nothing written: see vm/build.log."; fi
  BUILD_PID=
  [ -f "$IMG" ] || fail "The build made no image, nothing written: see vm/build.log."
  grep "^✓" "$LOG" || true
  echo "Image: $(basename "$IMG") ($(du -h "$IMG" | cut -f1))"
fi

# Puts the kept shows, versions and settings (not the old logs) on the new stick's Zcenery part.
restore() {
  for f in "$KEEP"/*; do
    [ -e "$f" ] && [ "$(basename "$f")" != logs ] && cp -R "$f" "$1"/ 2>/dev/null
  done
  BACK=1
}

# ---- write ----
echo "Writing (takes a few minutes) ..."
if [ "$OS" = Darwin ]; then
  diskutil unmountDisk "$DISK" >/dev/null
  RAW=${DISK/disk/rdisk}
  if dd if=/dev/zero of=/dev/null count=1 status=progress 2>/dev/null; then
    sudo dd if="$IMG" of="$RAW" bs=4m status=progress
  else
    sudo dd if="$IMG" of="$RAW" bs=4m
  fi
  sync
  # The new stick has its Zcenery part with a shows folder (D79): put the shows back.
  if [ -n "${KEEP:-}" ] && diskutil mountDisk "$DISK" >/dev/null 2>&1 && sleep 2 && [ -d /Volumes/Zcenery/shows ]; then
    restore /Volumes/Zcenery
  fi
  diskutil eject "$DISK" >/dev/null || true
else
  for p in $(lsblk -lnpo NAME "$DISK"); do sudo umount "$p" 2>/dev/null || true; done
  sudo dd if="$IMG" of="$DISK" bs=4M conv=fsync status=progress
  sync
  if [ -n "${KEEP:-}" ]; then
    sudo partprobe "$DISK" 2>/dev/null || sudo blockdev --rereadpt "$DISK" 2>/dev/null || true
    sleep 2
    PART=$(lsblk -lnpo NAME,LABEL "$DISK" | awk '$2=="Zcenery"{print $1}' | head -1)
    MNT=$(mktemp -d)
    if [ -n "$PART" ] && sudo mount -o uid="$(id -u)",gid="$(id -g)" "$PART" "$MNT"; then
      restore "$MNT"
      sync; sudo umount "$MNT"
    fi
    rmdir "$MNT" 2>/dev/null || true
  fi
  udisksctl power-off -b "$DISK" 2>/dev/null || true
fi
echo
echo "✓ Done. Take the stick out and start the laptop from it."
echo "  On a Mac or PC the stick shows a Zcenery drive with a \"shows\" folder: put .zhow show files there."
if [ -n "${KEEP:-}" ]; then
  if [ -n "${BACK:-}" ]; then echo "  Your shows are back on the stick (a copy stays in $KEEP)."
  else echo "  Your shows and logs are in $KEEP: copy the shows into the stick's shows folder."; fi
fi
exit 0
