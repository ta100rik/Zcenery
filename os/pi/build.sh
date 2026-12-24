#!/bin/bash
# Builds the Zcenery image for a Raspberry Pi 5 (D182) from Raspberry Pi OS Lite (arm64).
# Runs as root in the "pi" container of os/Dockerfile (os/build-pi.sh starts it):
#   os/pi/build.sh base.img.xz path/to/zcenery-aarch64 out.img [wing-firmware-folder]
# Same console as the laptop image: greetd starts sway, sway starts the app, the same OS files
# (os/config/includes.chroot) and the same Zcenery partition for shows and the log (D63, D79).
# What differs on the Pi:
#   - it is installed on the SD card (or a USB stick), not a live image: nothing is lost on a
#     power cut that the laptop's live image would keep;
#   - the app sits on the boot partition (zcenery/zcenery), so a new app build is one file to
#     copy onto the card from a Mac or PC (as D73 on the stick);
#   - Raspberry Pi OS's own kernel and firmware, for the Pi 5's graphics and both HDMI ports.
# APT_CONF: an extra apt setting file used only while building (a proxy, for example).
set -euo pipefail

os=$(cd "$(dirname "$0")/.." && pwd)
base=$1
app=$2
out=$3
wing=${4:-}
work=$(mktemp -d)
root=$work/root

cleanup() {
  set +e
  for m in dev/pts dev proc sys run; do umount "$root/$m" 2>/dev/null; done
  umount "$root" 2>/dev/null
  losetup -j "$out" | cut -d: -f1 | xargs -r -n1 losetup -d
  rm -rf "$work"
}
trap cleanup EXIT

# arm64 programs inside the image run through QEMU.
[ -d /proc/sys/fs/binfmt_misc ] && ! mountpoint -q /proc/sys/fs/binfmt_misc &&
  mount -t binfmt_misc binfmt_misc /proc/sys/fs/binfmt_misc
# Docker Desktop has them already; on Linux the container registers QEMU (F: works in the chroot).
[ -e /proc/sys/fs/binfmt_misc/qemu-aarch64 ] ||
  cat /usr/lib/binfmt.d/qemu-aarch64.conf > /proc/sys/fs/binfmt_misc/register

echo "Unpacking $(basename "$base") ..."
xz -dc "$base" > "$out"

# Room: 2 GB more for the system, then the Zcenery partition (FAT32, 256 MB) at the end.
truncate -s +2304M "$out"
sectors=$(($(stat -c %s "$out") / 512))
data=$((256 * 2048))
data_start=$(((sectors - data - 2048) / 2048 * 2048))
root_start=$(sfdisk -J "$out" | jq '.partitiontable.partitions[1].start')
echo "size=$((data_start - root_start))" | sfdisk -q -N 2 --no-reread "$out"
echo "start=$data_start, size=$data, type=c" | sfdisk -q --append --no-reread "$out"

# One loop device per partition (a container has no udev to make the partition devices).
part() {
  local start size l
  start=$(sfdisk -J "$out" | jq ".partitiontable.partitions[$(($1 - 1))].start")
  size=$(sfdisk -J "$out" | jq ".partitiontable.partitions[$(($1 - 1))].size")
  l=$(losetup -f --show -o $((start * 512)) --sizelimit $((size * 512)) "$out")
  echo "$l"
}
boot=$(part 1)
system=$(part 2)
zcenery=$(part 3)
e2fsck -fy "$system" >/dev/null || [ $? -le 1 ]
resize2fs "$system" >/dev/null
mkfs.vfat -F 32 -n Zcenery "$zcenery" >/dev/null

mkdir -p "$root"
mount "$system" "$root"
# The boot partition (FAT) is changed with mtools, without mounting it: a build container's
# kernel may have no FAT driver.
for m in dev dev/pts proc sys run; do mount --bind "/$m" "$root/$m"; done
cp --remove-destination /etc/resolv.conf "$root/etc/resolv.conf"
[ -z "${APT_CONF:-}" ] || cp "$APT_CONF" "$root/etc/apt/apt.conf.d/99zcenery-build"

# The packages of the laptop image that the Pi needs (os/config/package-lists), without the
# live-boot, x86 graphics and the start screen.
packages=$(grep -v '^#' "$os/pi/packages" | xargs)
echo "Installing: $packages"
chroot "$root" env DEBIAN_FRONTEND=noninteractive sh -c "
  apt-get update -q && apt-get install -y -q --no-install-recommends $packages && apt-get clean"

# The console's own files, as in the laptop image (zcenery finds the app on the boot partition
# by itself); then the Pi's own versions, if any.
# Plain copies (no -a): from a Windows folder every file arrives owned by the user and writable
# by all, and -a would also hand /etc's existing folders to that user. New files are root's;
# scripts (#!) get 755 and other files 644, as in git.
cp -R "$os/config/includes.chroot/." "$root/"
rm -rf "$root/etc/systemd/system/greetd.service.d" "$root/usr/share/plymouth"
[ ! -d "$os/pi/includes" ] || cp -R "$os/pi/includes/." "$root/"
(cd "$os/config/includes.chroot" && find . -type f) | while IFS= read -r f; do
  t=$root/${f#./}
  [ -f "$t" ] && [ ! -L "$t" ] || continue
  if [ "$(head -c 2 "$t")" = '#!' ]; then chmod 755 "$t"; else chmod 644 "$t"; fi
done
MTOOLS_SKIP_CHECK=1 mmd -D s -i "$boot" ::/zcenery 2>/dev/null || true
MTOOLS_SKIP_CHECK=1 mcopy -o -i "$boot" "$app" ::/zcenery/zcenery
# The wing's firmware next to the app (D193); /usr/share/zcenery/wing points there.
if [ -n "$wing" ]; then
  MTOOLS_SKIP_CHECK=1 mmd -D s -i "$boot" ::/zcenery/wing 2>/dev/null || true
  MTOOLS_SKIP_CHECK=1 mcopy -o -i "$boot" "$wing"/*.bin ::/zcenery/wing/
fi
mkdir -p "$root/usr/share/zcenery"
ln -sfn /boot/firmware/zcenery/wing "$root/usr/share/zcenery/wing"

chroot "$root" sh -e <<'EOF'
# Kiosk user and login, as the laptop image (os/config/hooks/live/0100-zcenery.hook.chroot).
useradd --create-home --shell /bin/sh --groups video,render,input,audio,dialout zcenery
systemctl enable greetd.service zcenery-data.service zcenery-log.service systemd-networkd.service
systemctl mask getty@tty1.service
# Local network only (D152), as on the laptop: systemd-networkd, not NetworkManager.
systemctl disable NetworkManager.service 2>/dev/null || true
# No first-start questions (user name, keyboard): the console has its own user.
systemctl mask userconfig.service 2>/dev/null || true
[ ! -d /etc/cloud ] || touch /etc/cloud/cloud-init.disabled
EOF

# Start straight into the console: no first-start resize ("resize" and the firstboot init: the
# Zcenery partition sits after the system), quiet, and the screen never goes blank.
cmdline=$work/cmdline.txt
MTOOLS_SKIP_CHECK=1 mcopy -n -i "$boot" ::/cmdline.txt "$cmdline"
sed -i -e 's# init=/usr/lib/raspberrypi-sys-mods/firstboot##' -e 's# resize##g' -e 's# quiet##g' -e 's# splash##g' \
  -e 's#$# quiet loglevel=3 consoleblank=0 vt.global_cursor_default=0#' "$cmdline"
MTOOLS_SKIP_CHECK=1 mcopy -o -i "$boot" "$cmdline" ::/cmdline.txt
cat "$cmdline"

rm -f "$root/etc/apt/apt.conf.d/99zcenery-build"
# Anything a package put in /boot/firmware while it wasn't mounted (the card's own boot
# partition is mounted over it on the Pi).
find "$root/boot/firmware" -mindepth 1 -delete
for m in dev/pts dev proc sys run; do umount "$root/$m"; done
umount "$root"

# The Zcenery partition with the shows folder, as on the laptop stick (os/data-part.sh).
mmd -i "$zcenery" ::/shows ::/logs
printf '%s\r\n' \
  'Zcenery SD card' \
  '' \
  'Put your show files (.zhow, for example from Zcenery Studio)' \
  'in the "shows" folder. On the console they are in Show files, under This console.' \
  'Shows you save on the console land here too, so you can copy them to your computer.' \
  '' \
  'The console writes what happened on each start to logs/log.txt.' > "$work/readme.txt"
mcopy -i "$zcenery" "$work/readme.txt" "::/READ ME.txt"
echo "✓ $out"
