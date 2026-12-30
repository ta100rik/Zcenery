# Zcenery Studio

Zcenery Studio is the same app as the console, as a normal program on a Mac, Windows or
Linux computer (D175). It is for the people who plan the night: DJs, event managers and
festival makers build the stage, the line-up and the scenes at home, and take the show to
the console on a USB stick.

## The Studio window (D181)

Studio is for preparing a show, so it has **Scenery and Build only**. The show plays in
Zcenery Live: from the console's USB stick, or on the same computer with **Play live**.

- **Menu bar:** File, Edit, View, Show and Help.
- **Toolbar:** the show (click it for the show files), Scenery or Build, Undo and settings.
- **Project tree** on the left: the stage, every fixture with its DMX address, the groups
  and the line-up (artists, songs, scenes). Click a row to go there.
- **3D stage** in the middle, with fixtures and outputs as tabs.
- **Line-up and tools** in a wide strip under the stage (the calm layout, on by default):
  what screen 2 shows on the console. The selection bar (dimmer, pan, tilt…) shows only once
  fixtures are picked or a scene is edited, and the Cmd line only while a command is typed.
  In the line-up, the chart is on the left and the picked block beside it. A scene's bar has
  the scene's colour; |↔| makes the picked block fill the time line, Ctrl and the wheel zoom
  around the pointer, and a dragged bar says where it lands. An artist or song clicked in the
  project tree scrolls into view.
  **New scene** (or + on a song) opens the scene editor: lights on the left, their colour,
  position or effect on the right, then Save scene. A light that gets a colour goes on at
  full, unless its brightness is set.
  **Save and next** saves and opens the next scene of the song, or a new one after the last.
  View › "Calm" off puts the tools on the right again, with the Line-up tab and Problems back.
- **Problems** as a badge in the status bar ("✓ No problems" or the count); a click opens the
  list: DMX channels that overlap, a fixture past channel 512, a line-up
  without artists, songs without scenes, and (warnings) circuits that trip or run over 80 % of
  their breaker with every fixture at full, from the Power & DMX plan. Click one to go there.
- **View menu:** Workspace (Ctrl+Shift+1), two windows like the console (Ctrl+Shift+2),
  side by side (Ctrl+Shift+3), only the 3D stage (Ctrl+Shift+4), console preview, exactly
  what the stick shows (Ctrl+Shift+5), full screen (F11), each panel on or off, bigger text
  for a touch screen, saved layouts and reset.

**Play live on this computer (Zyad, 26 Dec 2026):** the red *Play live* button, or Zcenery Live ›
Play live on this computer. See [Zcenery Live on Windows](#zcenery-live-on-windows).

**Set up Zcenery Live (D186):** Zcenery Live › Make a USB stick, or *Set up Zcenery Live…*
in the toolbar. Studio checks the show (errors in Problems stop it), gets Zcenery Live, the console
software (*Download Zcenery Live* fetches the newest `zcenery-live-amd64.iso` from the public
releases' latest download into the data folder's `live/`, checks it against that release's
`SHA256SUMS`, deletes it when it doesn't match and keeps it for the next stick until a newer
one is out; `ZCENERY_LIVE` points at a test server; *Use an image file instead* takes a file,
and *Find* looks in `live/`, Downloads, the data folder and `vm/`), lists
only USB sticks (never the disk the computer runs from) and asks you to type the stick's
name. It then asks for the computer's password (writing a whole disk needs it: pkexec on
Linux, the macOS password dialog, Windows' administrator prompt), copies the shows on the
stick to `stick-backups/` in Studio's data folder, writes the image, reads every byte back,
and puts the old shows and this show in the new stick's `shows` folder.

**Raspberry Pi 5 (Zyad, 21 Dec: Studio is the only way to set up Zcenery Live):** Zcenery Live
› Set up a Raspberry Pi, or *Raspberry Pi 5: SD card* at the top of the same window. Studio
downloads `zcenery-live-pi5-arm64.img.gz` from the same release, checks the packed file
against `SHA256SUMS`, unpacks it to `live/zcenery-live-pi5-arm64.img`, and writes it to the
SD card the same way (SD cards in a card slot are listed too: Windows' SD/MMC bus, Linux
`mmcblk` cards whose type is SD, never built-in eMMC). The Pi image has the same "Zcenery"
partition, so the show goes onto the card. Until a release has the Pi image, Studio says so;
*Use an image file instead* takes the build PC's `vm/zcenery-pi5-arm64.img`.

**Ctrl+K, Find anything (D189):** type part of a name to find a fixture, group, artist,
song, scene or menu action; Enter or a click goes there, Esc closes.

**Steps to a finished show (D185):** the toolbar shows Stage, Fixtures, DMX patch,
Line-up, Scenes and Check. A step turns green when the show has it; the next one is lit;
click one to go there. (Until 24 Dec 2026 Studio first asked for a role, which picked fewer
steps; Zyad had that taken out. Old settings files with a role still load.)

Studio and the console are two programs (D178): `zcenery-studio` from
[`apps/studio`](../apps/studio) (`make run-studio`) and `zcenery` from
[`apps/console`](../apps/console) (`make run`). Both use the same screens in `crates/lc-ui`.

## Zcenery Live on Windows

Zcenery Live is also a normal Windows program (`zcenery.exe`), next to the USB stick, which stays
(Zyad, 26 Dec 2026). Studio's installer brings it along with its own line in the Start menu. It is a
program of its own, so the lights keep playing when Studio closes or crashes.

- **Play live** saves the show and opens it in Zcenery Live. Both programs use the same data
  folder, so while Live runs Studio waits: it saves nothing and sends no DMX. When Live closes,
  Studio opens the show again with what changed in Live. `live.lock` in the data folder is how
  they know (`lc_store::live_lock`); Windows lets go of it when Live crashes. A second Live ends at
  once.
- **After a crash** or a restart of the computer, start Live again: it comes back in the same song
  for 30 minutes, as the console does (D200). The song goes on where the music is by now: the time
  that Live was away is added, and scenes that start on time or on a bar are caught up.
- **Two monitors:** screen 2 fills the second monitor; with one monitor there is the Screen 1/2
  switch. Settings › Screens & wing changes it. F11 makes the main window full screen.
- **USB DMX:** Settings › DMX outputs › Find USB interfaces. Windows doesn't always say which kind
  it is; click the kind to change it. FTDI's driver comes with Windows Update.
- **Faders:** the Zcenery wing and the X-Touch work through Windows' own MIDI (`midi/port.rs`).
- **Closing** during a song asks first. Live keeps the computer and the monitors awake.
- **Log:** `logs/live-log.txt` and `logs/studio-log.txt` in the data folder, of the last start.

Before a show on Windows: pause Windows Update, switch on Do not disturb, close other programs and
plug in the charger. The USB stick has none of these to think about, so it stays the safest way to
play a show.

The code also runs on a Mac and a Linux desktop; those are not tested.

## The library in Studio (D187)

The Library menu (or Ctrl+K "library") opens one dialog with three pages. Studio is where the
library is kept up; the website only shows it.

- **Find**: search by name, tag or maker, filter on venues, artists or scenes. A venue opens as
  the show (the current one is saved first); an artist joins the line-up; a scene goes into the
  song chosen in the line-up. Signed in, ★ stars a file. Finding needs no profile.
- **Report** (on Find, not on your own files or the examples): sends the same report as the
  website; it needs the Zcenery profile. The library rules are linked at the top of the
  dialog. The Microsoft Store asks for both (policy 11.12).
- **Share**: this show (the venue) or one artist of the line-up, with a name, a note, tags and
  what changed. Shared again with the same name it becomes a new version. A show with errors in
  Problems gets a warning first.
- **My files**: your shared files with their version, stars and downloads; Take out removes one.

Sharing and My files need the Zcenery profile; without it the page shows the sign-in card.
Calls run off the UI thread. Studio sends a file as JSON (`{ file, name, note, tags, changes }`
to `POST /api/library`); the server takes that next to the website's form. To try it locally:
`cd apps/server && PORT=8090 LIBRARY_DIR=/tmp/lib npm start`, then start Studio with
`ZCENERY_LIBRARY=http://127.0.0.1:8090`. Code: `crates/lc-ui/src/screens/studio/library.rs`.

## Undo history (D194)

Edit › Undo history (or the "Undo history" tab next to Problems at the bottom)
lists your last steps, newest first, each with how long ago it was and what it
changed ("Stage: fixture added", "Line-up: song removed"). Click a step to go
back to just before it; the steps after it go too. Ctrl+Z still undoes one step.

## Venue templates (D196)

File › Save as venue template… keeps the open show's rig: the room, stage,
trusses, fixtures, patch, groups, palettes, walk-in lamps, power and DMX outputs,
without the line-up or who made it. Templates are `.zhow` files in the `venues`
folder of Studio's storage. The start screen (File › New show or example…) lists
them under "New show in a venue": one click starts a new show with that rig and an
empty line-up. The same dialog replaces or deletes a template.

## The realistic 3D stage

On a computer with a graphics card the 3D view shows detailed models with real materials,
soft shadows and beams in the haze, in Studio and in Zcenery Live (Zyad, 26 Dec). The flat views
stay plain drawings. There are three qualities:

| Quality | Where it starts | Difference |
|---|---|---|
| Full | A separate graphics card, or a Mac with an Apple chip | Sharp, 13 lamps with shadows |
| Middle | Nowhere: Full steps down to it, for example on an older graphics card | A little fewer pixels, 7 lamps with shadows |
| Light | Graphics inside the processor, Raspberry Pi | Fewer pixels, 5 lamps with shadows |

Only what the camera sees is drawn. Things far away and shadows use the same models with about
a tenth of the triangles (the `-light.glb` files).

When pictures come too slowly it steps down by itself: Full, Middle, Light, and then the
simple drawing. Computers without a usable graphics card get the simple drawing at once. The log says
which one runs. `ZCENERY_STAGE=full`, `middle`, `light` or `simple` picks one by hand, to test or when
the graphics driver gives trouble.

The models are in `apps/web/models` (people and gear, shared with the website) and
`crates/lc-stage3d/models` (lights and furniture; `python build_gear.py`, then
`node apps/web/models/pack.mjs crates/lc-stage3d/assets/*.glb`).

## Fixtures in 3D: models and turning them

Every fixture kind has its own model on the 3D stage (Zyad picked built-in models,
GDTF makers' models later): a moving head has a base, a yoke that turns with pan and
a head that tilts; a par is a can, a profile a long barrel with a lens tube, a
fresnel a short drum, a bar a long box with a row of lenses, strobes and blinders a
flat panel, a laser a small box, hazers and foggers a machine with a nozzle.
Imported types get the model that fits what they can do and their name.

A fixture has a turn (`rot` in the show file, degrees clockwise from above, 0 faces
the audience). In 1 Scenery the one selected fixture shows handles like a 3D editor:
drag the yellow ring to turn it (15° steps, Shift for any angle), the red arrow to
slide it along its truss, red and blue to move a floor fixture, green to raise one
on a truss leg. The rotate tool or R turns the selected fixtures 45° (Shift: back),
and the fixture card has a "Turned" stepper. The right and middle mouse buttons now
only turn the view, so they no longer move a truss by accident.

## The start page

Studio's start screen is a page of its own below the menu, not a pop-up (Zyad,
20 Dec). At first start it asks who you are with four cards; then it offers New
show and Open a show, your venue
templates, recent shows and the example shows. "Back to <show>" or Escape returns
to the open show; File › New show or example… brings the page back. The console
keeps its own start dialog.

## What changed, before writing a stick

Step 1 of USB stick › Make a USB stick lists what changed since the show on the
plugged-in stick (same name), or else since the last stick Studio wrote (a copy is
kept in `sticks/` of Studio's storage once writing succeeds): fixtures added,
removed, moved, turned or re-patched, groups, stage pieces, the room, DMX outputs,
and the line-up down to each scene. The first stick of a show says all of it is new.

## GDTF fixture files

Build › Scenery › Import takes a `.gdtf` file (the maker's own fixture file, for
example from gdtf-share.com) as well as an Open Fixture Library `.json`; you can also
drop `.gdtf` files on the Studio window. Each DMX mode becomes a real channel layout
(dimmer, pan/tilt with fine channels, colour mixing, colour wheel, zoom, shutter; other
channels keep the maker's default value), plus beam angle and power for the power
planner. Imported fixtures show first in Real fixtures search. The 3D view keeps the
built-in model for now; the maker's own 3D model comes later.

## Finding fixtures online

Library › Find fixtures online (also Ctrl+K, and a button under Scenery › Fixtures)
searches by maker and model. Studio only; the console stays offline.

- **Open Fixture Library**: no account. The list of fixture files comes from the
  library's GitHub repository and is kept for a week; Add downloads the file.
- **GDTF Share**: the makers' own GDTF files. Each user signs in with their own free
  gdtf-share.com account, as GDTF Share asks of apps that connect directly. Name and
  password are kept in `gdtf-share.json` in Studio's data folder (readable by this user
  only) because a session ends after two hours; Sign out forgets them. The list is kept
  two hours, files are not kept. Files uploaded by the maker come first, files by users
  last and are labelled so.
- An added fixture works like an imported file: ready to hang, first under Real fixtures.
- "Powered by GDTF" is shown in the window, as GDTF Share asks.

## Song notes and suggested scenes

- **Notes for the operator (D212):** a song's detail in 2 Build has a notes box ("blinders
  on the drop"). They are saved in the show as the song's `notes` and the console shows
  them when the song starts.
- **Suggested starting scene (D215):** under the notes, pick an energy (Calm, Medium or
  High; the one from the song's BPM is marked) and press + to add a scene. Studio gives each
  group that has fixtures with colour or movement one look: movers get colour, tilt and zoom
  (and a slow sweep at High), colour fixtures the song's palette, a "front" group a warm key
  light. Lasers, hazers, strobes and blinders are left alone. The scene is a normal scene: keep
  it, change it with the pencil, or take it out. Show › Suggest scenes for songs without
  scenes does this for every empty song.

## Make your own effect

On the **Effects** page (and the console's Effects tab and top bar), pick lights and tap
**Make your own effect**, or the pencil on an effect that runs. An effect is a row of **steps**,
up to 16.

- Tap a step and it stands still on stage while you change it. Pick **Position**, **Colour**,
  **Brightness** or **Zoom** and tap what the lights do in that step. What the picked lights
  can't do is dim.
- **Positions** for moving lights are made on the 3D stage: drag the dot or the beam of a light
  to where it should shine. The others move along (**All together**), the other side goes the
  other way (**Mirrored**), or they stay (**One light**). **Fan** spreads them. Down, Front,
  Left, Right, Cross and Fan are ready to tap. **+ My position** keeps where the lights point,
  for every effect and scene of this show. Line, Circle and 8 fill all steps with that movement.
- Tap the **arrow** between two steps for how the lights get there: Snap, Quick, Halfway or
  Smooth, and how many beats that step takes. **The same between all steps** copies it.
- **+ Step** copies the open step; drag a step to another place; the bin takes it out.
- **Play** runs the effect, **Stand still** shows one step.
- **Order of the lights**: **Lights** goes from All together to One by one. **Direction**: first to last, last to first,
  from the middle, from both ends, or mixed up. **Groups of** lets lights beside each other do
  the same; **Mirror** turns the second half the other way.
- **Keep as my preset** puts it in My presets, for every scene of this show. Saving the scene
  keeps it in that scene.

Twinkle-like and fan effects make up their own values and have no steps; how they run can still
change. Code: `lc-model` `effects/step.rs`, `aim.rs`, `ingredient.rs` and `order.rs`, `lc-engine`
`playback/steps.rs`, `lc-ui` `shared/tools/maker/`,
`lc-widgets` `stage/aiming.rs`.

## Effect shapes on a group (D224)

Every running effect and every special on this page has its own small **Tap**: tapped, it
keeps that beat, whatever the Tap of the show says, and the scene keeps it. **Own beat**
lets it follow the show again; − and + under Every make a cycle half or twice as long.
A scene picked in the line-up shows on the 3D stage; the real lights don't follow it.

The **Effects** page of the scene editor has "Shape on a group": pick a group from the list, a shape
(chase, sine wave, fan, random), what it moves (brightness, colour, movement), the speed in
beats (it follows the tempo) and the size, then Add to scene. The 3D view runs it at once,
and Save keeps it in the scene; "This scene" lists it with its own Stop. It is the same
editor as the console's Live Effects tab (`console/shapes.rs`, `editor(…, studio: true)`).

## Fog and haze timers (D227)

A song's detail has "Fog and haze timer": seconds on, seconds off and the output. Below it
Studio says how many minutes of full output that makes an hour, in amber when it is over the
show's limit. The event's detail can switch on that limit (none by default; 15 minutes in any hour when first switched on);
the console stops the hazers above it.

## How it differs from the console

- **No Live.** The show plays in Zcenery Live, a program of its own.
- **One window.** Screen 1 and screen 2 are tabs at the top (or Tab on the keyboard).
- **Keyboard and mouse first.** A text field clicked with the mouse gets no on-screen
  keyboard: the real one types. A finger on a touch screen still gets it.
- **Its own data folder**, where each system expects it:
  - Mac: `~/Library/Application Support/Zcenery`
  - Windows: `%APPDATA%\Zcenery`
  - Linux: `~/.local/share/zcenery`
- **DMX is optional.** With a USB DMX interface plugged in it lights a real rig, as the
  console does; without one it plays on the 3D stage only.

## Building the installers

Each system builds its own installer, on that system (there is no build server while
GitHub Actions is off). Install Rust first (https://rustup.rs), then in the repository:

| System | Command | Result in `target/studio` |
|---|---|---|
| Linux | `make studio` | `.deb` and `.AppImage` |
| Mac | `make studio` | `.dmg` |
| Windows | `cargo install cargo-packager --locked --version 0.11.8` then `cargo packager -p lc-studio --release -f nsis` | a setup `.exe` |

No container is involved. On Windows Rust must be the MSVC version (see [`vscode.md`](vscode.md));
in VS Code it is **Run Task › Studio: build Windows installer**. Microsoft's C++ runtime goes
inside the program (`.cargo/config.toml`), so Studio also starts on a PC without it.

The packaging settings are in `apps/studio/Cargo.toml` under `[package.metadata.packager]`.

**Every computer (D188).** Studio runs on Intel and Apple Silicon Macs, on Windows
(x64, and ARM through Windows' own x64 emulation), and on Linux on x86_64 and 64-bit ARM,
including a **Raspberry Pi 4 or 5** with Raspberry Pi OS (64-bit) desktop:

| Computer | Command | Result in `target/studio` |
|---|---|---|
| Raspberry Pi 4/5 (on the Pi) | `make studio` | `.deb` (arm64) and `.AppImage` |
| Raspberry Pi 4/5 (from an x86_64 Linux PC) | `make studio-arm64` (needs `gcc-aarch64-linux-gnu`) | `zcenery_<version>_arm64.deb` |

Install the `.deb` on the Pi with `sudo apt install ./zcenery_<version>_arm64.deb`.
Studio draws with Vulkan, Metal or DirectX where it can and falls back to OpenGL by itself
when they can't start (older laptops, some Pi setups); `zcenery --opengl` asks for OpenGL
straight away. The console OS on a Pi 5 is a separate image (D182, `make pi`).

## The Microsoft Store package (MSIX)

The Store signs Studio for free, so people who get it there see no warning. On Windows, with
Rust (MSVC) and the Windows SDK:

```
powershell -ExecutionPolicy Bypass -File apps/studio/msix/build-msix.ps1
```

This makes `target/studio/zcenery-studio_<version>_x64.msix`, unsigned: the Store signs it after
the upload. What the Store reads is in `apps/studio/msix/AppxManifest.xml`; its Name, Publisher
and PublisherDisplayName must be the ones Partner Center shows under Product identity.

What is different when Studio runs from an MSIX (`lc_core::app_package::is_msix`):

- **Updates** come from the Store. Studio doesn't look for them itself.
- **Data** is in `%USERPROFILE%\Zcenery Studio`, because Windows deletes what a Store app wrote in
  `%APPDATA%` when it is uninstalled. The first start copies the data of a Studio that was
  installed with the setup program, without the downloads.
- **Version**: the Store takes no version that starts with 0, so 0.2.4 is 1.2.4.0 there.
- **Writing a USB stick or SD card** needs the `allowElevation` capability, which Microsoft
  approves per app: explain in the submission that Studio asks for it only to write a stick.

## Not signed during the beta

The Mac and Windows installers are not code signed for the beta (the owner's choice, D175),
so the first start shows a warning:

- **Mac (macOS 15 Sequoia and newer):** open Zcenery Studio once and close the warning, then
  System Settings › Privacy & Security › **Open Anyway** (shown for about an hour), and the password.
  The old right-click › Open way no longer skips the warning since macOS 15.
- **Windows:** on "Windows protected your PC" click More info, then Run anyway.

## Zcenery profile (part 2)

The owner chose one profile for both the library and updates. It is the library's own
account: Settings › Zcenery profile opens the library page in the browser, where people sign
in or join with Google (single sign-on, `apps/server/src/sso.ts`); the page hands Studio a one-time
ticket on a port of this computer. Studio never sees a password and keeps only the sign-in token, in `profile.json` in its data folder
(readable by this user only); Sign out asks the library to forget the
token. The console stays offline and has no profile. Code: `lc_io::profile`
(`current`, `sign_in`, `sign_out`, `Library` for library calls), the card is
`App::profile_panel`.

Author keys (`lc_io::keys`): each author has an Ed25519 key that stays on the console or in
Studio (`author.key`, readable by this user only). A USB stick carries only a backup sealed
with the author's PIN (6 or more digits; Argon2id at 64 MiB, then XChaCha20-Poly1305), to
bring the key to another console or computer. `make`, `mine`, `restore`, `AuthorKey::sign`,
`AuthorKey::backup` and `check` work offline; the screens for them come with the commits.

Show history (`lc_store::history`): every Store and Save becomes a commit kept next to the
show (`<name>.zhistory/`), so it travels on the stick. A commit's id is the SHA-256 of what
it holds, and its author signs the id with their key. Bringing in another copy's history
adds its commits after the ones already here; the next commit builds on the newest.

In Studio (File › History and author key…, or Ctrl+K "history"):

- **Your author key**: make one with your name, back it up to the USB stick sealed with a PIN
  (6 digits or more, typed twice), or bring yours from a stick with its PIN. The PIN work runs
  off the UI thread.
- **Save** (Ctrl+S, File › Save) is a commit, signed when there is a key; the status bar says
  so. A save of the same show adds nothing.
- **Versions**: newest first, with who (✓ signed, – not signed, ✗ signature does not match),
  when and what; Open this version opens it, and the next Save keeps it as the newest.
  Bring in from the USB stick takes the console's commits.
- The stick maker saves first and puts the show's history on the stick; a history already on
  the stick is joined, never replaced, so the console's commits stay.

Code: `crates/lc-ui/src/screens/studio/history.rs`; the shared commit is in
`crates/lc-ui/src/shell/history.rs`.

## Updates (SCRUM-26)

As the owner chose, Studio checks for a newer version once when it starts (and on Help ›
Check for updates…), shows what's new, and downloads and installs only after a yes. When one
is ready the menu bar says "Update 0.2.0 ready".

- A release is `studio.json`: version, date, what's new, and per computer (`linux-x86_64`,
  `linux-aarch64`, `windows-x86_64`, `macos-aarch64`, `macos-x86_64`) the installer's
  address, size and SHA-256. It is signed with the release key.
- Studio trusts only the public keys in `RELEASE_KEYS` (`crates/lc-io/src/online/update.rs`). While
  that list is empty, Studio says updates aren't switched on yet.
- The download goes to the data folder's `updates/`; it is used only when its SHA-256 matches
  the signed list, otherwise it is deleted. Then Studio hands the installer to the computer
  (Windows runs it, a Mac opens the .dmg, Linux opens the package).
- `ZCENERY_UPDATES` points Studio at another list (a local test server).

The owner chose to make and keep the release key on their own computer:

1. Once: `zcenery-studio --release-key "Zcenery releases"` makes the key in
   `~/.zcenery-release` (or `ZCENERY_RELEASE_DIR`), asks a PIN twice and writes a sealed
   backup `release-key.zkey` there. Keep that backup somewhere safe. Put the printed public
   key in `RELEASE_KEYS` and merge that.
2. Each release: build the installers (`make studio` …), write what's new in a text file,
   then `zcenery-studio --release 0.2.0 https://…/v0.2.0 notes.txt
   linux-x86_64=zcenery-studio_0.2.0_amd64.deb windows-x86_64=…setup.exe …` writes a signed
   `studio.json`. Upload it with the installers; Studio reads the list from `LIST`.
   `make release` (os/release.sh) does this for the Windows installer on the build PC and
   uploads the signed `studio.json` with every release; it stops when the key is missing,
   and when `version` in `Cargo.toml` isn't newer than the live release (raise it first:
   Studio only offers newer versions, and the first installers were 0.1.0).

A release on the Windows build PC, step by step:

1. In the Windows checkout, on the newest `main`: `cargo packager -p lc-studio --release -f nsis`.
2. In the WSL checkout, on the same commit: `bash os/release-build.sh` (console image and boot test).
3. In the WSL checkout, with `STUDIO_DIR` the Windows checkout and `ZCENERY_RELEASE_DIR` the key's
   folder: `STUDIO_DIR=/mnt/c/… ZCENERY_RELEASE_DIR=/mnt/c/… bash os/release.sh`. It takes the
   installer from there, signs `studio.json` with that `zcenery-studio.exe` and publishes. It stops
   when the two folders are not on the same commit. `STUDIO_DIR` must be a normal clone: git in
   WSL can't read a worktree that was made on Windows.

Where the releases are hosted is the same choice as where Studio gets the OS image (a card
with the owner); `LIST` points at the recommended public releases repo until then.
