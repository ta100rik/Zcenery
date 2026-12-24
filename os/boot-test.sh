#!/bin/bash
# Boot test (D171): starts the live image in QEMU like a laptop, takes a picture of the screen
# and reads the log the console wrote on its own stick, so a broken image is caught before it
# reaches a USB stick. On your own Linux computer, after make iso:
#   make boot-test     (or: bash os/boot-test.sh vm/zcenery-live-amd64.iso)
# Needs qemu-system-x86_64, mtools and python3 (no root); /dev/kvm makes it about ten times
# faster (without it, give it WAIT=300 or more). WAIT is the longest it waits: it looks at the
# screen every 10 s and goes on SETTLE seconds (default 20) after the app has drawn it twice.
# SMP sets the processors the test laptop gets (default 4).
# The picture and the log end up in OUT (default vm/boot-test/): screen.png, log.txt.
# KEEP=1 also keeps the stick (stick.img) to look at afterwards.
# It fails when:
#   - the console never wrote a log (it did not start, or found no stick);
#   - the app crashed (a Rust panic), started more than once, or sway had to start again;
#   - zcenery-screens never ran;
#   - the screen shows one flat colour after WAIT seconds (the app drew nothing).
set -euo pipefail

iso=$(realpath "$1")
here=$(cd "$(dirname "$0")" && pwd)
out=$(realpath -m "${OUT:-$here/../vm/boot-test}")
wait=${WAIT:-150}
settle=${SETTLE:-20}
fail() { echo "✗ $1" >&2; exit 1; }

rm -rf "$out"; mkdir -p "$out"
qemu=
tmp=$(mktemp -d)
trap '[ -z "$qemu" ] || kill "$qemu" 2>/dev/null || true; [ -z "${KEEP:-}" ] || mv "$tmp/stick.img" "$out/"; rm -rf "$tmp"' EXIT

# A copy of the image as the USB stick: the console writes its log on the stick's Zcenery partition.
cp "$iso" "$tmp/stick.img"
truncate -s +64M "$tmp/stick.img"

accel=tcg
[ -w /dev/kvm ] && accel=kvm
echo "Starting the image in QEMU ($accel), ${wait}s ..."
# One screen: QEMU without a window of its own switches a card's second output off, and a
# second card stops the console halfway. So the app runs as on a laptop alone (D53), with the
# Screen 1 / Screen 2 switch at the top. No 3D: sway and the app draw with the processor, as zcenery-session falls back to.
qemu-system-x86_64 -machine q35,accel=$accel -cpu max -m 4096 -smp "${SMP:-4}" \
  -device qemu-xhci -device usb-tablet \
  -drive if=none,id=stick,file="$tmp/stick.img",format=raw \
  -device usb-storage,drive=stick,removable=on,bootindex=0 \
  -device virtio-vga,id=gpu \
  -display none -serial file:"$out/serial.txt" \
  -qmp unix:"$tmp/qmp.sock",server=on,wait=off &
qemu=$!

qmp() {
  python3 -I - "$tmp/qmp.sock" "$1" <<'EOF'
import json, socket, sys
s = socket.socket(socket.AF_UNIX); s.connect(sys.argv[1]); f = s.makefile("rw")
f.readline()
for cmd in ({"execute": "qmp_capabilities"}, json.loads(sys.argv[2])):
    f.write(json.dumps(cmd) + "\n"); f.flush()
    while True:
        r = json.loads(f.readline())
        if "return" in r or "error" in r: break
    if "error" in r: sys.exit(r["error"]["desc"])
EOF
}

# Drawn: a screen picture with at least 5% of its pixels away from the background colour.
drawn() {
  qmp "{\"execute\":\"screendump\",\"arguments\":{\"filename\":\"$tmp/peek.ppm\",\"device\":\"gpu\"}}" 2>/dev/null || return 1
  python3 -I - "$tmp/peek.ppm" <<'EOF'
import re, sys
data = open(sys.argv[1], "rb").read()
head = re.match(rb"P6\s+(\d+)\s+(\d+)\s+\d+\s", data)
w, h = int(head[1]), int(head[2]); px = data[head.end():head.end() + w * h * 3]
seen = {}
for y in range(0, h, 8):
    for x in range(0, w, 8):
        i = (y * w + x) * 3; c = px[i:i + 3]; seen[c] = seen.get(c, 0) + 1
sys.exit(0 if 100 * (1 - max(seen.values()) / sum(seen.values())) >= 5 else 1)
EOF
}
# Look every 10 s; once the app has drawn its screen on two looks in a row, watch SETTLE seconds
# more (to catch a crash right after starting) and go on. At most WAIT seconds in all.
t=0; hits=0
while [ "$t" -lt "$wait" ]; do
  sleep 10; t=$((t + 10))
  kill -0 "$qemu" 2>/dev/null || break
  if drawn; then hits=$((hits + 1)); else hits=0; fi
  if [ "$hits" -ge 2 ]; then echo "The app drew its screen after ${t}s; watching ${settle}s more ..."; sleep "$settle"; break; fi
done
kill -0 "$qemu" 2>/dev/null || fail "QEMU stopped before the screens were taken."
qmp "{\"execute\":\"screendump\",\"arguments\":{\"filename\":\"$tmp/screen-1.ppm\",\"device\":\"gpu\"}}"
# Shut down as Settings › Shut down does (the power button), so the stick is unmounted
# cleanly; after 90 s pull the plug instead (the log is written to the stick every 2 s).
qmp '{"execute":"system_powerdown"}' || true
for _ in $(seq 90); do kill -0 "$qemu" 2>/dev/null || break; sleep 1; done
kill -0 "$qemu" 2>/dev/null && { echo "Did not shut down in 90 s: pulling the plug."; qmp '{"execute":"quit"}' || true; }
wait "$qemu" 2>/dev/null || true

# The pictures as PNG, and how much they vary: one flat colour means nothing was drawn.
for n in 1; do
  python3 -I - "$tmp/screen-$n.ppm" "$out/screen.png" <<'EOF' > "$tmp/spread-$n"
import re, struct, sys, zlib
data = open(sys.argv[1], "rb").read()
head = re.match(rb"P6\s+(\d+)\s+(\d+)\s+\d+\s", data)
w, h = int(head[1]), int(head[2]); px = data[head.end():head.end() + w * h * 3]
rows = b"".join(b"\0" + px[y * w * 3:(y + 1) * w * 3] for y in range(h))
chunk = lambda t, d: struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d))
open(sys.argv[2], "wb").write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
    + chunk(b"IDAT", zlib.compress(rows, 6)) + chunk(b"IEND", b""))
# Share of pixels that differ from the most common colour, sampled on a grid.
seen = {}
for y in range(0, h, 8):
    for x in range(0, w, 8):
        i = (y * w + x) * 3; c = px[i:i + 3]; seen[c] = seen.get(c, 0) + 1
total = sum(seen.values())
print(f"{w}x{h} {100 * (1 - max(seen.values()) / total):.1f}")
EOF
done

# The log from the stick's Zcenery partition (FAT, MBR type 12).
start=$(od -An -tu1 -j446 -N64 -v "$tmp/stick.img" | tr -s ' \n' ' ' | awk '{
  for (k = 0; k < 4; k++) { b = k * 16
    if ($(b+5) == 12) { print $(b+9) + $(b+10)*256 + $(b+11)*65536 + $(b+12)*16777216; exit } } }')
[ -n "$start" ] || fail "The image has no Zcenery partition."
MTOOLS_SKIP_CHECK=1 mcopy -n -i "$tmp/stick.img@@$((start * 512))" ::logs/log.txt "$out/log.txt" 2>/dev/null ||
  { echo "On the stick's Zcenery partition:" >&2
    MTOOLS_SKIP_CHECK=1 mdir -/ -i "$tmp/stick.img@@$((start * 512))" :: >&2 || true
    KEEP=1
    fail "The console wrote no log on the stick. The stick is kept as $out/stick.img; see also the picture."; }

echo "Screen: $(cat "$tmp/spread-1")% not background"
grep -E "zcenery.*(screen 1:|touch )" "$out/log.txt" || true

problems=()
grep -q "panicked at" "$out/log.txt" && problems+=("the app crashed: $(grep -m1 'panicked at' "$out/log.txt")")
# The app says "Zcenery <version> ... starts" once; a second time means it stopped and greetd
# started it again (its last words before that are in the log).
starts=$(grep -c "zcenery: Zcenery .* starts" "$out/log.txt")
[ "$starts" -eq 1 ] || problems+=("the app started $starts times instead of once")
# In QEMU (no 3D) sway stops once and starts again drawing with the processor. More than once
# means the app or sway stopped and greetd started them again.
[ "$(grep -c 'sway stopped' "$out/log.txt")" -le 1 ] || problems+=("sway or the app started again after stopping")
grep -q "screen 1: " "$out/log.txt" || problems+=("zcenery-screens never ran")
for n in 1; do
  awk '{ exit !($2 >= 5) }' "$tmp/spread-$n" || problems+=("the screen shows one flat colour: the app drew nothing")
done

if [ ${#problems[@]} -gt 0 ]; then
  printf '✗ %s\n' "${problems[@]}" >&2
  echo "See $out: screen.png, log.txt" >&2
  exit 1
fi
echo "✓ The image starts and the app draws its screen. Picture and log in $out"
