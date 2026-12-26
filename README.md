# Zcenery

*Build your scene.*

A free lighting console you build yourself: a modular, 3D-printable "wing", a bootable OS that runs the show (**Zcenery Live**), and a desktop app to prepare it (**Zcenery Studio**). Show files use the `.zhow` extension; all Zcenery files (`.zhow`, `.zinger`, `.zong`, `.zcene`) are plain JSON.

**Early days:** the software can be downloaded and passes its automated tests, but it is not yet proven on real shows, and the wing's hardware is still a design. Keep your normal lighting desk ready.

- **Outputs:** 1 DMX port on the console (universe 1), more universes with USB DMX interfaces (Enttec DMX USB Pro, Open DMX USB) in the laptop, Art-Net, sACN
- **Inputs:** motorized faders (1–6 modules of 4, clip-on), key modules, 6 encoders, keys, two touchscreens, keyboard and mouse (every screen; F1 shows the keys)
- **Prepare:** Zcenery Studio on Windows, Mac, Linux or a Raspberry Pi: the stage, the fixtures, the line-up and the scenes; it also writes the console's USB stick ([`docs/studio.md`](docs/studio.md))
- **Play:** your own x86_64 laptop, booting this project's OS from USB, or Zcenery Live as a normal Windows program; one USB-C data cable to the console. A Raspberry Pi 5 image is built too, not yet tried on a real Pi (D182)
- **What you need:** a PC (x86_64) booting the Zcenery USB stick, plus the console (wing), a Behringer X-Touch as faders (D238) **or** just a USB DMX interface (D52). Shows and logs stay on the stick, in its Zcenery drive (D63, D79)
- **Software:** Rust
- **Built with AI:** developed with Claude (Anthropic's AI assistant) working as an agent; development keeps using agentic AI, the owner decides what gets built and checks the results, and a change is merged only once its tests pass

See [`docs/product.md`](docs/product.md) for the whole product on one page, [`ARCHITECTURE.md`](ARCHITECTURE.md) for how the parts fit together, [`docs/decisions.md`](docs/decisions.md) for every approved decision, [`apps/`](apps) and [`crates/`](crates) for the code, [`firmware/`](firmware/README.md) for the wing's Picos, [`os/`](os/README.md) for the bootable image and how to try it in VirtualBox, and [`docs/marketing/`](docs/marketing) for the website's pages and legal texts. Numbers such as D119 in the texts and code point to that decision in the list.

## Download

| What | For |
|---|---|
| **[Zcenery Studio for Windows](https://github.com/ta100rik/zcenery-releases/releases/latest/download/zcenery-studio-setup.exe)** | Preparing shows and making the USB stick; from the version after 0.2.7 also Zcenery Live as a Windows program ([`docs/studio.md`](docs/studio.md#zcenery-live-on-windows)). Not signed yet, so Windows warns the first time |
| **[Zcenery Live (zcenery-live-amd64.iso)](https://github.com/ta100rik/zcenery-releases/releases/latest/download/zcenery-live-amd64.iso)** | The console, for a 64-bit Intel or AMD laptop |
| [start-zcenery.command](https://github.com/ta100rik/zcenery-releases/releases/latest/download/start-zcenery.command) | Runs Zcenery Live in VirtualBox on a Mac |

[Checksums](https://github.com/ta100rik/zcenery-releases/releases/latest/download/SHA256SUMS) · [all versions](https://github.com/ta100rik/zcenery-releases/releases)

The easy way: install Studio and click **Set up Zcenery Live…**; it downloads Zcenery Live, checks it and writes the stick with your show on it. By hand also works: write the .iso with balenaEtcher, Rufus in DD mode or `dd`. The step-by-step guide is on [zcenery.nl/start.html](https://zcenery.nl/start.html).

Studio for Mac, Linux and Raspberry Pi has no public download yet: pack it yourself with `make studio` ([`docs/studio.md`](docs/studio.md)). Releases are built and published from the owner's computer with `make release` (GitHub Actions is off, D124), so the newest download can be a little behind `main`.

## Status

The code on `main` is version 0.2.4.

| Part | What | State |
|---|---|---|
| Zcenery Live | The console app on a Debian live USB image, on two screens: Scenery, Build and Live (the faders play the scenes of the song, D119), outputs, show files with versions. Every stick has a **Zcenery** drive with a `shows` folder (D79): [`os/`](os/README.md) | Ready to test |
| Zcenery Studio | The desktop app to prepare a show and write the stick or SD card (D175, D186): [`docs/studio.md`](docs/studio.md) | Ready to test; Windows installer public |
| Raspberry Pi 5 image | The same console on a Pi 5, `make pi` (D182) | Built, not tried on a real Pi, not in the downloads yet |
| Wing | Console driver, simulated wing and Pico firmware with updates from the console (D193): [`firmware/`](firmware/README.md). The programmer's own keys and encoders are still to do | Written, waits on parts for the first hardware test (M9) |
| Website | [zcenery.nl](https://zcenery.nl) in English and Dutch: library, 3D configurator with price and parts list, getting started, help, what's new; its own server: [`apps/server/`](apps/server/README.md) | Live |
| Hosting | k3s on two Hetzner servers with Terraform: [`infra/`](infra/README.md); domain, DNS, email records and backups on Cloudflare: [`infra/company/`](infra/company/README.md). About €17 a month together (D167, D168) | Live |
| Next | First tests on real lights and the wing's parts, then a beta with 6 to 8 founding testers (D172) | Next |
| Install to disk | Whole-system A/B updates | On hold: the console stays a live USB (D69). App and wing firmware updates come on a USB stick (D208) |

"Ready to test" means built and passing the automated tests (`make test`); it is not yet proven on real rigs.

## Work on the code

You need Rust 1.95 or newer, Node.js 22.6 or newer and Python 3 (`pip install -r apps/web/requirements.txt`).

| Command | Does |
|---|---|
| `make run` | Starts the console app in a window (Linux or Mac); Tab switches between screen 1 and 2, Settings → Screens → Two opens both |
| `make run-studio` | Starts Zcenery Studio |
| `make test` | All checks: Rust format, clippy and tests, website and server tests |
| `make site` | The website with its server on http://localhost:8080 |
| `make studio` | Packs Studio for this computer |

**On Windows, or in VS Code:** no `make` needed. `cargo run -p lc-studio` starts Studio, and [`docs/vscode.md`](docs/vscode.md) has the setup and ready-made build, test, run and debug tasks. Rust needs its MSVC version there, with the Visual Studio C++ Build Tools: if a build asks for `gcc`, run `rustup default stable-x86_64-pc-windows-msvc`. If the terminal doesn't know `cargo`, close VS Code completely and open it again.

## Build the image yourself

In Docker, on Linux or a Mac (start Docker Desktop or Rancher Desktop first). More in [`os/README.md`](os/README.md).

| Command | Does |
|---|---|
| `make usb` | Builds the image and writes it to the USB stick you pick, or the only one there is (it keeps the stick's shows and logs in `~/Zcenery-backup-…` first) |
| `make vm` | Builds the image and starts it in VirtualBox on two screens (Mac) |
| `make iso` | Only builds: `zcenery-live-amd64.iso` and `start-zcenery.command` in `vm/` |
| `make pi` | Builds the Raspberry Pi 5 image into `vm/` |

## Example shows and the library

**Example shows:** [`data/examples/`](data/examples) holds five shows, each with a made-up line-up of artists, songs, scenes and effects, and walk-in lamps that are on from start-up: `Koningsdag-2027.zhow`, the built-in example; `Polderpop-Hoofdpodium.zhow`, a made-up festival main stage with a day of Dutch artists; and three made-up venues: `Podium-Kelder.zhow`, a small stage with LED pars and dimmers, `Clubzaal-West.zhow`, a club hall with moving heads, ledbars and 13 universes, and `Schoolzaal-Oost.zhow`, a school hall with four flown bars, floor pixel bars and three spots on one dimmer channel. All are under **Example show** on the start screen, and in the website's library.

**Library:** [zcenery.nl/library.html](https://zcenery.nl/library.html) is where people share shows, artists and scenes: anyone can find and download them, and Studio's Library menu takes them into your show and shares your own. Sharing, starring and reporting take an account; everyone signs in with Google, and no email address is kept. Signing in from Studio needs version 0.2.4 or newer (the public download is still 0.2.3). Files have versions, forks and a team of owners (D145, D150–D153); a reported file is checked by plain code and an admin decides. The console itself stays offline: files reach it on the USB stick (D152).

## Licences

| Part | Licence |
|---|---|
| Zcenery's own code (app, OS tools, firmware) | [Apache License 2.0](LICENSE), copyright Bites & Bytes ([`NOTICE`](NOTICE)) |
| Hardware designs (not published yet) | CERN-OHL-S-2.0 |
| Docs, guides, pictures | CC BY-SA 4.0 |
| Fonts, the Open Fixture Library's data and three.js | Their own licences, listed in [`NOTICE`](NOTICE) |
| The Zcenery name and logo | Trademark of Bites & Bytes |

Plain-words version: [`docs/marketing/legal/licences.md`](docs/marketing/legal/licences.md).

## Questions and security problems

For questions, email [info@zcenery.nl](mailto:info@zcenery.nl). Found a security problem? Please don't open a public issue: see [`SECURITY.md`](SECURITY.md).

## Workflow

Each change is a pull request, merged once `make test` passes on our own computer (GitHub Actions is off, D124). The owner decides what gets built and checks the results; every decision goes into [`docs/decisions.md`](docs/decisions.md).
