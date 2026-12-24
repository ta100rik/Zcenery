# Wing firmware (M9)

Firmware for the Raspberry Pi Picos in the fader wing. All the logic lives in
`crates/lc-wing`, which is shared with the console and tested there against a simulated
wing (`lc_io::wing::sim`). The two boards here only read and drive the hardware.

| Board | Folder | What it does |
|---|---|---|
| Fader module | `fader-module/` | 4 motor faders, 12 keys with lights, answers on the RS485 bus |
| Programmer | `programmer/` | Runs the RS485 bus and shows up as the USB MIDI device "Zcenery Wing" |
| Every Pico | `bootloader/` | Starts the firmware; after an update, starts the new one on trial (D193) |
| Both boards | `boot/` | The bootloader's update area, for `lc_wing::update` |

Not done yet: the programmer's own 24-key pad, page keys and encoders. Their pins wait
for the programmer's board.

## Build

`make wing-firmware` (from the repo root) builds everything into `target/wing/`: the
`.elf` files for a first flash, and `programmer.bin` and `fader-module.bin`, the files the
console sends to the wing. The console image puts those two in `/usr/share/zcenery/wing`
(or set `ZCENERY_WING_FIRMWARE` to their folder).

Without make (Windows too): `cargo build --release` here, then `python3 firmware/make-uf2.py`
(VS Code task *Wing firmware: build UF2*). It writes the same `.elf` and `.bin` files plus a
`.uf2` per board, to drag onto the Pico's `RPI-RP2` drive (hold BOOTSEL while plugging it in).

## First flash (once per Pico)

Hold BOOTSEL while plugging the Pico in, then load the bootloader and the board's
firmware (picotool):

```sh
picotool load -v -t elf target/wing/bootloader.elf
picotool load -v -x -t elf target/wing/fader-module.elf   # or programmer.elf
```

## Updates from the console (D193)

Settings › Screens & wing › **Update wing firmware**: the console sends the new firmware to
every fader module (through the programmer, over the bus) and then to the programmer.

- Flash layout (`app-memory.x`, `bootloader/memory.x`): bootloader 24K, its state 4K, the
  running firmware 512K, the update area 516K.
- The new firmware goes into the update area while the old one keeps running. Nothing
  changes unless the whole image arrives with the right CRC-32.
- After a restart the bootloader swaps it in (power-cut safe) and starts it on trial. It
  must confirm itself within 60 s: the programmer once the console talks to it, a fader
  module once the programmer gives it an address. If it crashes, hangs (the watchdog
  bites after 8 s) or doesn't confirm, the next start swaps the old firmware back.
- A trial firmware takes no new update until it confirmed itself.
- Try it without hardware: `ZCENERY_SIM_WING=3 ZCENERY_WING_FIRMWARE=target/wing make run`.

## Fader module pins

| Pico | Goes to | Notes |
|---|---|---|
| GP0 / GP1 | MAX3485 DI / RO | UART0, the bus, 1 Mbit/s |
| GP2 | MAX3485 DE + /RE (tied) | high while sending |
| GP4 / GP5 | MPR121 SDA / SCL | I2C0, address 0x5A; electrodes 0–3 to the fader knobs' touch wires |
| GP16 / GP17 / GP18 / GP19 | MCP3008 DOUT / CS / CLK / DIN | SPI0; channels 0–3 to the fader wipers (3.3 V across the tracks) |
| GP6 + GP7, GP8 + GP9, GP10 + GP11, GP12 + GP13 | TB6612FNG AIN1 + AIN2 / BIN1 + BIN2 | one PWM slice per motor (20 kHz); PWMA, PWMB and STBY tied to 3.3 V; VM 10 V |
| GP20 / GP21 / GP22 | key rows Go / Flash / Back | driven high one at a time |
| GP14, GP15, GP26, GP27 | key columns, fader 1–4 | pull-down; a diode per key (anode on the row side) so any number of keys can be held |
| GP28 | WS2812B data in | 12 LEDs, one under each key: Go, Flash and Back of fader 1, then of fader 2, and so on |

Key bit `fader × 3 + key` (Go 0, Flash 1, Back 2) is how the bus reports them.

## Programmer pins

| Pico | Goes to |
|---|---|
| USB | the hub inside the programmer, so the console sees "Zcenery Wing" |
| GP0 / GP1 / GP2 | its MAX3485, as on the modules |

## Before the public launch

The programmer uses pid.codes' test USB id (1209:0001). A product id of its own is free
from pid.codes for open hardware, or comes with a paid USB vendor id.
