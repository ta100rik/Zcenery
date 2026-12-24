#!/usr/bin/env python3
"""Put the wing firmware into target/wing/, on any computer (Windows too, no make needed).

Run `cargo build --release` in firmware/ first (VS Code: task "Wing firmware: build UF2").
For each board this writes, into target/wing/ at the repo root:
  <board>.elf  for picotool (first flash, see firmware/README.md)
  <board>.uf2  to drag onto the Pico's RPI-RP2 drive (hold BOOTSEL while plugging it in)
  <board>.bin  programmer and fader-module only: the files the console sends to the wing,
               the same bytes `make wing-firmware` makes with llvm-objcopy

Only Python 3 itself is needed (no pip packages).
Run from anywhere: python3 firmware/make-uf2.py
"""
import shutil
import struct
import sys
from pathlib import Path

FIRMWARE = Path(__file__).resolve().parent
RELEASE = FIRMWARE / "target" / "thumbv6m-none-eabi" / "release"
OUT = FIRMWARE.parent / "target" / "wing"
BOARDS = ["bootloader", "fader-module", "programmer"]
WITH_BIN = ["fader-module", "programmer"]

FLASH_START = 0x1000_0000  # the RP2040's flash (XIP) starts here
FLASH_END = 0x1100_0000
RP2040_FAMILY = 0xE48B_FF56
UF2_MAGIC = (0x0A32_4655, 0x9E5D_5157, 0x0AB1_6F30)
UF2_FLAG_FAMILY = 0x0000_2000
PAYLOAD = 256  # bytes of firmware in each 512-byte UF2 block


def flash_segments(elf: bytes):
    """The parts of the ELF that go into flash: (address, bytes), sorted by address."""
    if elf[:4] != b"\x7fELF" or elf[4] != 1 or elf[5] != 1:
        sys.exit("not a 32-bit little-endian ELF file")
    phoff, = struct.unpack_from("<I", elf, 28)
    phentsize, phnum = struct.unpack_from("<HH", elf, 42)
    segments = []
    for i in range(phnum):
        p_type, p_offset, _vaddr, p_paddr, p_filesz = struct.unpack_from("<IIIII", elf, phoff + i * phentsize)
        # PT_LOAD with bytes in the file, stored in flash (p_paddr is where it is stored,
        # also for data that is copied to RAM at start-up).
        if p_type == 1 and p_filesz and FLASH_START <= p_paddr < FLASH_END:
            segments.append((p_paddr, elf[p_offset:p_offset + p_filesz]))
    if not segments:
        sys.exit("no flash segments in the ELF file")
    return sorted(segments)


def to_bin(segments) -> bytes:
    """One image from the first to the last byte, gaps filled with 0 (like objcopy -O binary)."""
    start = segments[0][0]
    image = bytearray(max(addr + len(data) for addr, data in segments) - start)
    for addr, data in segments:
        image[addr - start:addr - start + len(data)] = data
    return bytes(image)


def to_uf2(segments) -> bytes:
    """UF2 blocks of 256 bytes on 256-byte pages; unused bytes are 0xFF (erased flash), and
    pages with nothing in them are left out (like elf2uf2-rs and picotool)."""
    pages = {}
    for addr, data in segments:
        for i, byte in enumerate(data):
            page = (addr + i) & ~(PAYLOAD - 1)
            pages.setdefault(page, bytearray(b"\xff" * PAYLOAD))[(addr + i) - page] = byte
    out = bytearray()
    for n, page in enumerate(sorted(pages)):
        block = struct.pack("<8I", UF2_MAGIC[0], UF2_MAGIC[1], UF2_FLAG_FAMILY, page, PAYLOAD,
                            n, len(pages), RP2040_FAMILY)
        block += bytes(pages[page]) + bytes(476 - PAYLOAD) + struct.pack("<I", UF2_MAGIC[2])
        out += block
    return bytes(out)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for board in BOARDS:
        elf_path = RELEASE / f"zcenery-{board}"
        if not elf_path.exists():
            sys.exit(f"✗ {elf_path} is missing: run `cargo build --release` in firmware/ first")
        segments = flash_segments(elf_path.read_bytes())
        shutil.copyfile(elf_path, OUT / f"{board}.elf")
        (OUT / f"{board}.uf2").write_bytes(to_uf2(segments))
        made = ["elf", "uf2"]
        if board in WITH_BIN:
            (OUT / f"{board}.bin").write_bytes(to_bin(segments))
            made.append("bin")
        print(f"✓ {board}: " + ", ".join(f"target/wing/{board}.{ext}" for ext in made))


if __name__ == "__main__":
    main()
