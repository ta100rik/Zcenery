# Zcenery: fact sheet

*Build your scene.* Light design for everyone: a free, community-built lighting console by Bites & Bytes.

> **In development.** Software free for everyone; hardware published as open designs (CERN-OHL-S).

> Specifications are design targets from the approved architecture. Items marked † are verified in later milestones (see the roadmap).

## Reference wing (optional)

Zcenery also runs without the wing: a laptop, a DMX interface or Art-Net node, and your fixtures are enough.

| | |
|---|---|
| **Faders** | 100 mm motorized, touch-sensitive, in clip-on modules of 4 (1 to 6 modules); the OS finds them while it runs and learns their order when you press Go on each module (Settings › Screens & wing › Wing, with "Learn the order again"); a test page moves each motor, lights each key and shows each fader; a fader whose motor fails only takes over once a hand brings it to the level, so the light never jumps; the wing's firmware is updated from the console over USB, no computer needed, and a failed update keeps the old firmware; the hardware test comes when the parts arrive; no wing: faders and keys on screen |
| **Fader keys** | 3 per fader (Go, Back, Flash), on the fader modules |
| **Programmer** | 26 mechanical keys (24-key pad + 2 page keys), 6 push encoders; add key modules of 12 keys |
| **Screens** | Laptop touchscreen (screen 1) + any monitor as screen 2, worked with mouse and keyboard; Settings › Screens & wing shows the monitors to swap them or pick the touch panel's monitor; the reference wing uses a 15.6" 1920 × 1080 touchscreen |
| **Status light** | RGB LED strip, colour per fader and state |
| **Outputs** | 1 isolated 5-pin XLR DMX port on the console (universe 1); more universes with USB DMX interfaces in the laptop (Enttec DMX USB Pro, Open DMX USB); Art-Net 4 and sACN (E1.31) over Gigabit Ethernet |
| **Connection to the computer** | 1 × USB-C (data and laptop charging) + 1 × HDMI |
| **Front panel** | USB-A for show sticks and updates, RJ45, HDMI, USB-C, DMX XLR |
| **Power** | One power cable for the whole console: a USB-C power brick that also charges the laptop |
| **Case** | 3D-printed (PETG recommended), parts sized for a 256 × 256 mm bed |

## Software (Zcenery OS: free, every feature included, no tiers)

- Interface designed around **pictures**: fixtures as icons, colours as swatches, movements as shapes; short labels for screen readers
- Designed for **keys, touch, or keyboard and mouse**: every action works each way, F1 shows the key map; big touch targets, high contrast

- **Line-up:** a night as building blocks: the venue, its artists, their songs and the scenes in each song, shown as a chart with icons (a person, a note, a stage). Add with +, copy a scene into any song, find any name, Undo for every change
- **Scenes:** made on one screen, the lights on the left and their colour, position or effect on the right; a scene picked in Studio's line-up shows on the 3D stage, not on the real lights; a scene is the full picture, so the stage always looks the way it was built. Each scene shows its contents as icons and a small stage picture of its beams
- **Live:** pick a song and every fader is one of its scenes (Go, Flash, fade in on top); Next song and Song before on the master; scenes as big tiles on screen 2
- **Specials:** small **special scenes** that take over only the fixtures you set (the front spots on a performer) while the rest of the scene keeps playing, switched on and off live; a **blackout special** that takes every fixture dark except the ones you pick (the door or exit lights), on and off with a tap on its fader; and strobe, blinder, blackout, sweep, chase or burst effects on the fixtures you pick, for 1 to 32 beats. Live they sit on the wing faders (blend in, Flash for full) and as pads on screen
- **One big Tap:** a pad next to the master sets the tempo for every effect, special and song, the effects stored in scenes too; each effect keeps its own speed against the beat, or its own Tap, without a jump when the tempo changes; it flashes on the beat and shows the BPM
- **Behringer X-Touch:** an X-Touch or X-Touch Compact (Mackie Control mode) as a cheap fader surface: 8 motor faders play the song's scenes, the main fader is the master, SELECT/SOLO/MUTE are Go/Flash/Back, ◀◀ ▶▶ change the song, BANK the page; the Zcenery wing wins when both are plugged in. Tested on a simulated X-Touch so far
- **Blind:** build the next scene during the show, with a small picture of what the audience sees
- One round colour picker: colour and saturation in one touch
- Programmer: tap to pick one fixture, double-press to add or remove, drag a box in 3D; Next/Prev step through the selection; Clear all in one tap; dim to 0 is a light out
- Effects in two taps from the top bar: pick a kind (intensity, colour, movement, beam), tap a preset, or make your own from up to 16 steps of position, colour, brightness and zoom, pointing the lights by dragging their beams on the 3D stage; keep your own as presets (own effects not run on real lights yet)
- Fixtures: the **Open Fixture Library** built in, browsed A to Z by brand; online (Studio 0.2.6) 2,301 fixtures from 217 brands from the Open Fixture Library and **QLC+**, no account needed, by brand or type of light; on their real DMX channels, colour wheels included; OFL import; one-channel lamps may share a dimmer channel; swap a fixture type and every scene keeps working
- **Stage in three steps:** 1 the room (width, depth, height in metres, or a ready-made club, school hall, theatre or festival stage), 2 trusses and scenery, 3 fixtures; 3D, top, front and side views at once; sizes typed to the centimetre; spread evenly, mirror, measure, view from the audience, warnings, undo every stage edit
- Real-time **3D stage**, with detailed models, soft shadows and beams in the haze on a computer with a graphics card; trusses named where they hang (Front, Mid, Back, sides); fixtures under a truss, on its legs or on the floor; rig check one fixture at a time
- Walk-in and walk-out lamps light the room as soon as the console starts
- The venue around the stage: curtains, rows of chairs, bar, table, FOH desk and pillars
- A show file opens in Build, ready to play; Reset puts the scene you edit back as it was stored
- HTP intensity / LTP attribute merge, grand master
- **Power & DMX planner** (Build): each truss as a circuit with watts and amps at full against its breaker, the phases and the supply the rig needs, and a DMX check per universe; watts from the fixture data, or a typical figure you can type over
- **Paperwork as one PDF:** patch sheet (every fixture by DMX address, with its truss), lighting plot from above, and the running order (artists, songs with tempo and length, scenes and what starts them); A4, black and white, saved from Show files to the console or the USB stick, made offline
- Show files: `.zhow` (open, versioned JSON; artists, songs and scenes travel as `.zinger`, `.zong` and `.zcene`, JSON too), auto-save after every change with the last 20 versions; every Store and Save on the console and every Save in Studio is a version in the show's history, which travels with the show on the USB stick: see who changed what, and go back to any version; every Zcenery USB stick has a **shows** folder you can fill from any Mac or PC
- **Zcenery Studio** (beta): a desktop workspace for Mac (Intel and Apple Silicon), Windows, Linux and Raspberry Pi 4/5 (arm64 .deb, 64-bit Raspberry Pi OS), with an OpenGL fallback for older graphics, to prepare the stage, fixtures, line-up and scenes at home, built like a code editor: menu bar, project tree, 3D stage with the line-up and tools under it (shown only when needed), a command line that appears while you type, and a Problems badge in the status bar (overlapping DMX channels, a fixture past channel 512, songs without scenes, and a warning for a circuit that would trip or run over 80 % of its breaker at full); a start page with a new show, recent shows, example shows and your **venue templates** (File › Save as venue template… keeps a venue's rig; one click starts a new show there with an empty line-up); every fixture kind has its own 3D model (a moving head's yoke pans and its head tilts), turned and moved with handles like a 3D editor (also turned in any direction, resized by dragging, and stood on top of a stage deck; also: several of the same fixture hung at once, spread evenly with consecutive DMX addresses and optionally made a group (on the console's Fixtures step too), your own named groups for Zcenery Live, a Generic/Online switch in the fixture library, each fixture's own name, colour and notes (shown on Zcenery Live), and Open Fixture Library .json import by drag and drop next to .gdtf); opens on a start page and shows the same six steps to a finished show for everyone, green when done; **Library › Find fixtures online** searches the Open Fixture Library (no account) and the makers' own GDTF files on GDTF Share (each user signs in with their own free account), Studio only, the console stays offline; **.gdtf** files import with a real channel layout per mode, beam angle and power; **File › History and author key…**: an author key with a PIN-sealed backup on the USB stick, every Save signed, a list of versions (who, when, what) to open any of them, and the console's versions brought in from the stick; **suggested scenes:** a first scene per song from its BPM and an energy (Calm, Medium, High), or Show › Suggest scenes for every song without scenes; lasers, hazers, strobes and blinders are left alone; **operator notes** per song, shown on the console while the song plays; **Edit › Undo history** lists the last steps (what changed, how long ago); a click goes back to just before one; **Ctrl+K** finds any fixture, group, artist, song, scene or menu action; View menu layouts, including a preview of exactly what the console shows; Scenery and Build only, because the show itself runs in Zcenery Live; on Windows the installer also brings **Zcenery Live** as a program of its own, opened with **Play live** (not tried with a real DMX interface or second monitor yet; the USB stick stays the safest way); **Make a USB stick:** Studio first shows what changed since the stick's show or the last stick it wrote (fixtures, patch, stage, line-up down to each scene), checks the show (errors stop it), writes the Zcenery image (.iso) to a USB stick (only USB sticks are listed, you type the stick's name to confirm, with the computer's password prompt), reads every byte back, keeps the stick's old shows on the computer and puts them and the show on the new stick
- Two screens, two jobs: one shows what is happening, the other is where you operate; unplug screen 2 and plug it back in and windows and touch find their own screen again
- **RDM** (USB DMX Pro lines): Settings › DMX outputs › Find fixtures on universe N lists the fixtures on the line, marks new ones, address clashes and fixtures without an address, patches the new ones at their own address with their real footprint, and moves a clashing fixture to a free address; during the show a **fixture health** watch asks RDM fixtures about errors, temperature and lamp hours and spots fixtures that stop answering ("⚠ N fixtures" chip, health list; never stops the show). Tested on a simulated line so far; tested on a simulated line so far
- **Show clock** on screen 2 in Live: the time, what's left of the song and of the artist's set (amber in the last 30 s), and the next song; the song's operator notes in an amber box
- **Palettes** tab in Live: big buttons for the built-in and your own colours and positions; with nothing selected a tap changes every fixture; also big group buttons (including the groups named in Studio) and "+ Store colour" / "+ Store position" pads, so palettes work by touch without a keyboard
- **Effects** tab in Live: pick a group, a shape (chase, sine wave, fan, random), a speed in beats that follows the tempo, and a size; several effects run at once. The same shapes go into scenes in Studio (scene editor, Effects), with a live 3D preview
- **Fog and haze timers:** per song on/off intervals and an output level; an optional hourly limit per show (none by default); fog and haze stop by themselves on blackout, at the end of the show, above a set limit and on quit or restart. Studio sets the timer per song and the optional limit per event (1 to 60 min)
- Keys are icons: hold or right-click one to see its name
- Settings in big tiles: language, wing, DMX, network, update
- UI in English and Nederlands; more languages are one table each
- Five example shows, from a school hall to a festival main stage, each with a line-up to play
- On the website: a **console configurator** that makes your parts and print list (the show maker moved into Zcenery Studio)
- **Library**: browse and download venues, artists and scenes on the website; take them into your show and share your own from the Library menu in Zcenery Studio; teams of owners (the venue crew, the artist's lighting technician), versions with a note on what changed, "built on" links, designer pages, stars and trending, as on GitHub. People sign in with Google and pick a name (no email address kept), needed only to share or star
- **Offline console:** the console never goes online; shows from the library come to it on a USB stick and keep who made them

## Reliability and safety by design

| | Target |
|---|---|
| DMX refresh | Fixed 44 Hz, jitter < 5 ms † |
| Screen freeze or UI crash | Light output continues with the last state |
| Show load / start-up | Fades in, never snaps to full or to black |
| Power cut or crash | Comes back where the show was (song, scene, faders); the song goes on where the music is by then (tested on Linux, not yet on Windows or the stick) |
| Show backups | A copy of the shows on the stick at every start; the last 10 kept. For 10 s after the start a Restore button (or R) opens an earlier backup or version; what it replaces stays in the versions |
| Soak test | 8 hours without a dropped frame or crash † |
| Boot to usable console | ≤ 30 s on a 10th-gen Intel laptop † |
| Updates | Console: a signed update of the app and wing firmware from a USB stick in Settings › System; a new version starts on trial, and if it doesn't run in 3 starts the console goes back to the one before. Studio: checks for a new version, shows what's new, installs only after a yes and only releases signed with the Zcenery release key |
| Secure Boot | Stays on (signed boot chain) |
| Network | No open services except Art-Net/sACN; no remote login by default |

## Computer requirements

- x86_64 laptop or PC, able to boot from USB (Intel 8th gen or newer recommended, 8 GB RAM)
- Raspberry Pi 5 (arm64): coming, the image is built and in testing, not yet confirmed on a real Pi; once a release has the image, Studio downloads it and writes the SD card (no other tool needed); at its first start it checks both HDMI screens, a USB DMX interface and a touch panel, shows what's missing and what to do, and saves the result in logs/selfcheck.txt on the card
- Touchscreen laptop recommended (it becomes screen 1)
- No Ethernet port needed: the wing has its own
- Try it first: Zcenery OS runs in VirtualBox

**Built to last:** modules unplug and can be repaired or swapped one at a time; no computer built in (uses your laptop); case parts print on a desktop printer; open designs.

**How it's made:** developed with Claude, an AI assistant by Anthropic, used as an agent; a person decides what is built and checks the results; every change has to pass its tests; every milestone tested; every new image boot-tested on a virtual two-screen laptop.

More at zcenery.nl.

Bites & Bytes · zcenery.nl · info@zcenery.nl
