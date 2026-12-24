#!/bin/sh
# Gives the .iso its own Zcenery partition (FAT32, 256 MB) with a "shows" folder (D79), so every
# stick written from it (with make usb, balenaEtcher, Rufus or dd) has a folder for .zhow show files
# right away: on a Mac or PC before the first start, and in Show files on the console.
# Runs in the compile container (xorriso, dosfstools, mtools). Usage: data-part.sh vm/x.iso
#
# The partitions sit one after the other (D85): 1 the ISO, 2 the EFI boot partition, 3 Zcenery (named ZCENERY before D100).
# live-build puts the EFI partition inside the ISO's, and macOS turns down a partition table
# with a partition inside another, so a Mac never showed it. The EFI partition is moved
# behind the ISO instead. Partition 1 stays: the console mounts the ISO from it, which leaves
# Zcenery free to mount too (Linux won't mount a partition of a disk that is mounted whole).
# Tested in QEMU: BIOS and UEFI start, and Linux mounts partition 1 and Zcenery side by side.
# Does nothing (but the FAT check) when the image has this layout already; the app swap (D73)
# keeps it.
set -eu
iso=$1

# The MBR entries as "number start size type", from the image itself.
entries() {
  od -An -tu1 -j446 -N64 -v "$iso" | tr -s ' \n' ' ' | awk '{
    for (k = 0; k < 4; k++) { b = k * 16
      start = $(b+9) + $(b+10)*256 + $(b+11)*65536 + $(b+12)*16777216
      size = $(b+13) + $(b+14)*256 + $(b+15)*65536 + $(b+16)*16777216
      if (size) printf "%d %d %d %d\n", k + 1, start, size, $(b+5) }
  }'
}

# FAT keeps where its partition starts ("hidden sectors", in the boot sector and its copy).
fix_fat() {
  start=$(entries | awk '$4 == 12 { print $2 }')
  for at in 28 $((6 * 512 + 28)); do
    off=$((start * 512 + at))
    for i in 0 1 2 3; do
      printf '%b' "\\0$(printf %o $(((start >> (8 * i)) & 255)))" |
        dd of="$iso" bs=1 seek=$((off + i)) conv=notrunc 2>/dev/null
    done
  done
}

done=$(entries | awk '$1 == 1 { end = $2 + $3 } $4 == 239 { efi = $2 } $4 == 12 { data = 1 }
  END { print (data && efi >= end) ? 1 : 0 }')
if [ "$done" = 1 ]; then
  fix_fat
  exit 0
fi

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
img=$tmp/data.img
mkfs.vfat -C -F 32 -n Zcenery "$img" $((256 * 1024)) >/dev/null 2>&1
mmd -i "$img" ::/shows ::/logs
printf '%s\r\n' \
  'Zcenery stick' \
  '' \
  'Put your show files (.zhow, for example from Zcenery Studio)' \
  'in the "shows" folder. On the console they are in Show files, under This console.' \
  'Shows you save on the console land here too, so you can copy them to your computer.' \
  '' \
  'On every start the console copies the shows to the "backups" folder, one folder' \
  'per start with its date and time, and keeps the last 10.' \
  '' \
  'The console writes what happened on each start to logs/log.txt.' > "$tmp/readme.txt"
mcopy -i "$img" "$tmp/readme.txt" "::/READ ME.txt"

# The EFI boot image, as the El Torito catalogue names it.
efi=$(xorriso -indev "$iso" -report_el_torito as_mkisofs 2>/dev/null | sed -n "s/^-e '\(.*\)'$/\1/p")
[ -n "$efi" ] || { echo "✗ No EFI boot image in $iso" >&2; exit 1; }
xorriso -osirrox on -indev "$iso" -extract "$efi" "$tmp/efi.img" >/dev/null 2>&1
# Named after the project too (D100): live-build leaves it without a name, so a Mac or PC
# showed it as "NO NAME". The firmware starts from it by its type, never by its name.
fatlabel "$tmp/efi.img" "Zcenery EFI" >/dev/null 2>&1
xorriso -indev "$iso" -outdev "$iso.new" -boot_image any replay \
  -boot_image isolinux partition_entry=off \
  -append_partition 2 0xef "$tmp/efi.img" -append_partition 3 0x0c "$img" -commit >/dev/null 2>&1
mv -f "$iso.new" "$iso"
fix_fat
echo "Added the Zcenery partition with a shows folder."
