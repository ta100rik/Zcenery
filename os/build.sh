#!/bin/sh
# Builds the Zcenery live .iso (D54, D55).
# Needs root, Debian 13 and live-build. Usage: os/build.sh path/to/zcenery
# (os/build-iso.sh passes /dev/null and puts the app in afterwards, so both build at the same time.)
# The image ends up in os/build/zcenery-live-amd64.iso, or in the folder OUT.
# WORK sets the work folder (make iso keeps it in a Docker volume); its package cache is kept between builds.
set -eu

here=$(cd "$(dirname "$0")" && pwd)
bin=$(realpath "$1")
out="${OUT:-$here/build}"
work="${WORK:-$out}"

mkdir -p "$work" "$out"
cd "$work"
find . -mindepth 1 -maxdepth 1 ! -name cache -exec rm -rf {} +

# live-config runs only what the kiosk needs (D192): its other parts (users, sudo, locales,
# keyboard, desktops) took about 40% of the start, and the image sets these up itself.
lb config \
  --distribution trixie \
  --archive-areas main \
  --binary-images iso-hybrid \
  --debian-installer none \
  --memtest none \
  --iso-application Zcenery \
  --iso-volume Zcenery \
  --chroot-squashfs-compression-type zstd \
  --bootappend-live "boot=live live-config.components=nss-systemd,hostname quiet splash loglevel=3 systemd.show_status=false rd.udev.log_level=3 vt.global_cursor_default=0 live-config.noautologin"

cp -r "$here/config/." config/
# Boot menu shows the Zcenery logo (brand guide: boot splash): live-build's own menus, our splash.
for d in grub-pc isolinux; do
  [ -d "/usr/share/live/build/bootloaders/$d" ] || continue
  mkdir -p config/bootloaders
  cp -a "/usr/share/live/build/bootloaders/$d" config/bootloaders/
  # Own copies of linked files, so the edits below never write into live-build itself.
  find "config/bootloaders/$d" -type l | while read -r l; do
    if [ -f "$l" ]; then cp --remove-destination "$(readlink -f "$l")" "$l"; fi
  done
  for f in "config/bootloaders/$d"/splash.svg*; do
    if [ -e "$f" ]; then cp "$here/brand/splash.svg" "$f"; fi
  done
  rm -f "config/bootloaders/$d/splash.png"
  cp "$here/brand/splash.png" "config/bootloaders/$d/splash.png"
done
# Start straight away: no waiting in the boot menu for Enter (isolinux counts in 1/10 s, 0 = forever).
if [ -f config/bootloaders/grub-pc/grub.cfg ]; then
  sed -i 's/^\( *\)set timeout=.*/\1set timeout=0/' config/bootloaders/grub-pc/*.cfg
  echo 'set timeout=0' >> config/bootloaders/grub-pc/grub.cfg
fi
f=config/bootloaders/isolinux/isolinux.cfg
if [ -f "$f" ]; then
  sed -i -e '/^timeout /d' -e '/^prompt /d' "$f"
  printf 'prompt 0\ntimeout 1\n' >> "$f"
fi
# The app sits next to the OS on the stick, not inside it (D73): /usr/bin/zcenery starts it from
# there, so a new app build only needs this one file swapped in the .iso (os/build-iso.sh).
install -D -m 755 "$bin" config/includes.binary/zcenery/zcenery

# Pack the OS on every core: zstd is fast to make and to start from (xz takes much longer).
MKSQUASHFS_OPTIONS="-processors $(nproc)" lb build
# Copy, not mv: on a Mac the folder is shared from the host, where mv can't keep the root owner.
cp live-image-amd64.hybrid.iso "$out/zcenery-live-amd64.iso"
rm live-image-amd64.hybrid.iso
