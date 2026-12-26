# Zcenery: the product (Step 1 overview)

**Status: approved by the owner (Step 1, December 2026).**

*Build your scene.* One page with everything Zcenery is and can do, so nothing is missed before approval. The numbers in brackets point to [`decisions.md`](decisions.md); the details live in [`design/`](design).

## 1. What it is

- A **lighting console you print yourself**: a modular "wing" of 3D-printed modules, played by **your own laptop** beside it, a **computer built into the wing**, or both. The laptop runs the Zcenery OS from a USB stick, or on a Raspberry Pi 5 (D11, D15, D182).
- Made for hobby, club, commercial and paid shows, so the reliability bar is high (D13).
- **Simple first**: pictures and icons instead of text, big touch buttons, one way of working in three steps (D28, D30, D44).
- Free and open: no tiers, no account needed, works offline: the console has no online functions; shows come by USB stick (D152). Not a copy of another brand (D1).
- **No console needed**: one laptop, a second screen and an Enttec DMX USB Pro are enough; touch is optional. The faders and keys then appear on screen 2, and the Enttec sends universe 1. With only the laptop's screen, a switch at the top flips between screen 1 and screen 2 (D44, D52, D53).

## 2. Business rules (checked in every step)

| Rule | In practice |
|---|---|
| **Pictures, not text** | Scenes, effects and blocks show live mini pictures (D30, D123, D125); keys, encoders, Go/Back/Flash are icons; hold any key or icon to see its name (D44, D46) |
| **Simple buttons, no complex functions** | One action per button; three modes in a fixed order (D28); KISS everywhere (no special Go colour) |
| **Touch first, every action three ways** | Touch, console key/encoder or keyboard and mouse send the same command; targets ≥ 10 mm; F1 shows every key (D156); an on-screen keyboard opens for every text and number field (D164) |
| **The owner decides** | Every step and decision approved by the owner; every change reviewed before merge (D9) |
| **Quality** | `make test` passes before every merge; KISS and DRY. How the parts fit: [`ARCHITECTURE.md`](../ARCHITECTURE.md) |
| **Safe output** | No blackout or sudden full-on at start, crash or show load; a show always opens with every fader at 0 (D34) |

## 3. Hardware

| Part | What it does |
|---|---|
| **Programmer** (always one, always rightmost) | 6 push encoders, 24-key pad (D38), 2 page keys, front USB-A for the show stick and updates (D45); holds the **one DMX port** (universe 1), the USB hub, the **USB-C** socket to the laptop (data + charging), HDMI, optional RJ45 and the **USB-C power input** + switch (D42, D43, D49) |
| **Fader modules** (1–6) | 4 motorised, touch-sensitive 100 mm faders + 12 keys (Go, Back, Flash per fader), own Pico (D4, D26) |
| **Key modules** (0–4) | 12 extra keys, own Pico (D41) |
| **Side cap** (left end) | A plain end cover (D45) |
| **Computer module** (0 or 1, beside the programmer) | A small mini PC (Intel N100/N150, 12 V) under a printed grille, on its own 12 V step-down; HDMI for both screens and a USB socket for the Zcenery Live stick. The buyer picks: own computer, built in, or both. With both, a button gives the wing to one of the two. Designed on paper, not built yet (Zyad, 26 Dec 2026) |
| **Joining** | Snap clips, no tools, and one link cable per joint: 12 V + RS485 bus (D42) |
| **Screens** | Always two touchscreens: screen 1 = the laptop (in a printed cradle) or a 15.6"/10.1" touchscreen; screen 2 = 15.6" 1920×1080 (or 10.1") above the faders (D16, D27, D41) |
| **Status light** | RGB LED strip: colour per fader and state (D19) |
| **Power** | **One power cable for the whole console**: a USB-C power brick (140 or 240 W) into the programmer feeds every module, the screens and the hub, and charges the laptop; no mains inside the printed case (D49) |
| **Computer link** | Own computer: one USB-C cable: data, and charging for the laptop; the laptop does the work (D42, D49) |
| **More DMX** | Extra universes only through USB DMX interfaces in the laptop: Enttec DMX USB Pro or Open DMX USB (D43); plus Art-Net 4 and sACN over Ethernet (D6) |
| **Printing** | Bambu P1S, 256 mm bed; every part split to fit (D18) |
| **Ordering** | The console configurator on the 3D wing page makes the order list (CSV, PDF) and the print list; it is the only kit list, there is no hand-made copy (D41) |

## 4. The OS

- Minimal Debian, boots straight into the console app; **sway** kiosk, each window and touchscreen pinned to its own screen (D11, D22).
- **Two images**: x86_64 (laptop, older MacBook, VirtualBox) and a Raspberry Pi 5 image (arm64, Raspberry Pi OS Lite base) (D182).
- **A/B updates** with signed RAUC bundles from a USB stick; Secure Boot can stay on (D23).
- **Detects the wing** while it runs: clip a fader module on or off and its strips appear or disappear; **no wing connected → the wing appears on screen 2** (D44).
- Software in **Rust** (egui, wgpu), the engine on its own 44 Hz thread; Pico firmware in Rust too (D10, D24, D25).
- The .iso is built on your own computer with `make iso` or `make usb` (D72). Without a usable graphics chip (a virtual machine without 3D) it draws with the processor instead, so it still starts (D57).
- Our code is under the **Apache License 2.0**, copyright Bites & Bytes (D56).

## 5. The software: three steps

| Step | What you do |
|---|---|
| **Start screen** | Open a show (internal, USB, computer), Example show, Start from scratch, recent shows (D37) |
| **1 Scenery** | Build the venue (decks, trusses, LED walls, stairs, speakers, performers) and hang fixtures from the library: moving heads, static, effects, atmosphere (D28, D36). 3D tools like Blender, each also a touch button (D33). Fixtures hang under a truss, on a truss leg at a height (D78), or stand on the floor (D32). Patch: tap a fixture, set universe and address; overlaps in red, "next free address" (D35). Work light to see the rig clearly. Swap fixtures for another type and keep every scene (D93). Rig check: one fixture at a time lights up and you say if it works (D94) Building goes in three steps (D163): **1 Room** (width, depth, height in metres), **2 Trusses & scenery** with four views at once (3D, top, front, side: drag a truss up to set its height; pieces snap to each other with a guide line; arrows nudge; copy beside), **3 Fixtures**. Helpers (D166): ready-made stages, spread evenly, mirror left/right, undo for every stage edit, the audience view, a measure tool, warnings. |
| **2 Build** | Make the looks on screen 2 (D65, D77): groups, colour, position, and effects in two taps (pick a kind, tap a preset; keep your own as presets; every running effect has a Stop, D99); the scenes of each song in the line-up, edited with the pencil (D113); one big Tap for the tempo of every effect, special and live song (D157); specials on any scene, each on the fixtures you pick: strobe, blinder, blackout, sweep, chase or burst, for a few beats, on the scene's Go and on the wing's faders and Live's pads while the scene plays (D158, D160); one round colour picker for colour and saturation together (D161); everything previewed live in 3D. The rig is locked |
| **Line-up** | A festival night as building blocks (D101–D105, on Build screen 2 in the app; find any name with the magnifier, D133): a **.zhow** holds the venue rig and running order; each artist is a **.zinger** with their own fixtures and songs; each song is a **.zong**, with a **mini .zong** inside it (a few scenes with fade and hold, e.g. the transition into the next song); each scene a **.zcene** stored per group. The technician places the artist's fixtures and merges their groups into the venue groups. Shown as a Gantt chart on Build screen 2; scenes move on by Go, time or bar; transitions between songs; next song on a tap or automatic. Build mode opens on the line-up, which always starts as the venue with one artist playing one song; **+** on a row adds an artist, a song or a scene, double-tap a song to play it, space is Go and N the next song (D109). The pencil next to a scene edits it with 1 Groups, 2 Colour, 3 Position, 4 Effects, then save (the four pages only show while a scene is edited, D115); a scene is the full picture: when it plays, the stage looks exactly as it was built, whatever played before (D113). |
| **Download** | The newest image is on the website (Download) and on GitHub Releases, built and published by GitHub after every change to the app or the OS on main; you can still build it yourself (D110) |
| **3 Live** | Play the line-up (D119): screen 1 shows the line-up, its timeline counting hours into the night from 0 h; pick a song and **every fader is one of its scenes**: Go plays the scene, Flash holds it at full, the fader brings it in on top. The master strip has the grand master, **Next song** and **Song before**. Screen 2 shows the song's scenes as big tiles to tap, busking (select & colour) and the magic sheet. No cue lists: old shows' cue lists open as songs with scenes. Every scene shows what is in it as icons (colour dots, move, zoom, effect) and a **stage picture**: the stage seen from the audience, each lit fixture throwing a beam in its colour (D125) and the line-up lights the artist, song and scene that play in amber (D123). |

Always there:

- **Programmer**: select fixtures by tapping (one tap picks one, a double-press adds or removes, D127), Next/Prev to set them one by one (D130), groups or `101 Thru 106`; set values with encoders or `@ 50`; Store, Update, Delete, Highlight, Undo (last 30 changes, the line-up too, D131), Clear (D38). **Blind** (eye-slash, key B) keeps your changes off stage until you turn it off (D126). **Make your own groups** with **+** or `Store Group Enter` (D47).
- **Show files**: `.zhow` (versioned JSON; older `.zcene` shows still open) in the `shows` folder of the stick's **Zcenery** drive, which a Mac or PC can open too (D79), or on another USB stick; open, save, delete, import, export; damaged or newer files are refused with a clear message (D7, D21, D34). **Auto-save** after every change, with the last 20 versions to restore (D48). A show keeps everything you set up (D89): the line-up and its scenes, every fader's level and scene, the programmer, the selection, Haze and the DMX outputs; opening it fades the faders back in over 3 seconds. **Paperwork** (D179): one PDF with the patch sheet, the lighting plot from above and the running order, from Show files.
- **Power & DMX** (D183): a tab in Build with every circuit (one per truss, plus the floor; move selected fixtures to another circuit), its watts and amps at full against its breaker, the phases and the supply the rig needs (one 16/32 A plug or three-phase up to 125 A). Watts come from the fixture's data, else a typical figure you can type over. Per DMX universe: channels used, last address, overlaps, addresses past 512 and more than 32 fixtures on one line.
- **Outputs**: DMX universe 1 from the console, more via USB DMX, Art-Net and sACN; outputs always visible in the status bar.
- **Fixtures**: every fixture of the Open Fixture Library (657 from 138 brands): browse them A to Z by brand as on its manufacturers page, or search by brand or model, and pick the DMX mode (D159); the console sends every channel where the real fixture expects it (16-bit pan/tilt, RGB(W) or CMY, the colour wheel to the nearest colour, shutter open). Open Fixture Library files can still be imported; imported types travel inside the show (D8, D51, D98).
- **Settings** (gear icon): language (English and Nederlands, D12, D39, D134), wing, DMX interfaces, network (local DHCP for Art-Net and sACN), update from USB (D50).
- **Two screens, two jobs** (D77): screen 1 shows what is happening (3D stage and the **Now** panel: what plays, grand master); screen 2 is where you operate.
- **Prototype only**: screen 2 can open in its own window, to try the two-screen layout on two monitors.

## 6. Not in version 1

- Building a show from plans, photos or PDFs (a separate tool later, D35).
- Mains power inside the case (D42).
