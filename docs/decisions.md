# Decisions

What the owner decided, merged by subject and written as it stands now. The numbers at the end of each line are the original decision numbers; their full text is in git history. New decisions get a number from the planning thread and go into the matching line here.

## Product

| Subject | Decision |
|---|---|
| Name and brand | Zcenery, by Bites & Bytes. Own names, artwork and file extensions, no copying of other brands. One-line Z logo, amber to magenta diagonal. (D1, D21, D64, D88) |
| Licences | Code Apache 2.0, hardware CERN-OHL-S-2.0, docs CC BY-SA 4.0. (D56) |
| Who it is for | Hobby to paid shows, so reliability comes first; DJs, venues, festival makers and lighting designers. (D13, D185) |
| Look | Pictures over text everywhere; holding or hovering shows a name. English, Dutch as the first second language, all text in one table per language. (D12, D30, D39, D44, D46, D107, D123, D134, D137) |
| Input | Everything works by touch (44 px targets), keyboard and mouse; an offline on-screen keyboard with letters, signs and a number pad. (D122, D156, D164) |

## Hardware

| Subject | Decision |
|---|---|
| The wing | 3D printed on a Bambu P1S. Fader modules of 4 motor faders, each with its own Pico, joined with snap clips and one link cable (12 V + RS485). The programmer module (24-key pad, 6 encoders, page keys, USB hub) is the one main part and talks USB MIDI to the computer. RGB strip for lighting. A Settings test page moves each motor, lights each key and shows each fader. A fader whose motor is stuck or off only takes over once a hand brings it to the level. A Behringer X-Touch or X-Touch Compact (Mackie Control mode) works instead, as the cheap way to start: 8 faders play scenes, the main fader is the master, SELECT/SOLO/MUTE are Go/Flash/Back, ◀◀ ▶▶ change the song, BANK the page; the wing wins when both are plugged in. (D2–D5, D18, D19, D26, D31, D38, D42, D45, D203, D204, D238) |
| Power | One USB-C PD brick into the programmer; it also charges the laptop over the data cable. No mains inside the case. (D49) |
| Configurator | The website's 3D configurator picks 1–6 fader and 0–4 key modules; the hardware list is generated from its data; Copy link puts the build in the address so others open the same console and kit list. (D41, D197) |
| Screens | The laptop is screen 1. Screen 2 is any monitor, touch optional. One screen gets a Screen 1/2 switch. Screens and touch are placed again after every replug; Settings shows the monitors and can put each touch panel on another monitor when the guess is wrong. (D15, D16, D27, D53, D62, D170, D174, D198) |
| DMX | The console has one DMX port (universe 1, Enttec Pro protocol). More universes come from USB DMX interfaces (Enttec Pro, Open DMX) or Art-Net/sACN. It also runs with no console, just a USB DMX interface. The console finds RDM fixtures on a USB Pro line, patches the new ones at their own addresses and flags fixtures that share channels. During the show it asks those fixtures, one short RDM question every 250 ms between frames, for errors, temperature and lamp hours, and notices lost ones: a small warning in the top bar, never a stop. (D6, D43, D52, D60, D116, D211, D226) |
| Firmware | Rust on the Picos (Embassy), sharing messages with the app (crates/lc-wing, firmware/). Written, waits on parts for a hardware test (M9). The console updates the wing's firmware over USB: a bootloader on every Pico starts new firmware on trial and goes back to the old one if it fails. (D24, D193) |

## Console OS

| Subject | Decision |
|---|---|
| Image | Debian live image on a USB stick, x86_64, plus a Raspberry Pi 5 image. Boots into sway as a kiosk with the app on two screens. It stays live: installing to disk and whole-system updates are on hold. A new app and wing firmware come as a USB update (`make update`), signed with the release key; it starts on trial and goes back to the app before if it doesn't run a minute in 3 starts. On its first start a Pi checks both HDMI outputs, USB DMX and touch and shows pass or fail. (D11, D20, D22, D54, D57, D69, D182, D208, D221) |
| The stick | A Zcenery partition holds shows, settings and logs, and is readable on Mac and PC. It is found as the FAT partition named Zcenery (the ISO has that name too). Every start backs up the shows to backups/ on the stick when they changed, keeping the last 10. For 10 s after the start a Restore button (or R) opens restore mode: any show from those backups or an earlier version opens as the current show, no computer needed. (D63, D79, D85, D100, D192, D207, D220) |
| Offline | The console never goes online; files come on the USB stick. (D152) |
| Builds | Built on your own computer (`make iso`, `make usb`, `make pi`, `make boot-test`), with the app next to the OS so an app change rebuilds in seconds; the wing's firmware is built with it and sits next to the app. The Windows Studio installer is built directly on Windows, without a container. Studio is also packed as an MSIX for the Microsoft Store, which signs it for free (Zyad, 24 Dec). `make release` publishes the download. (D70–D73, D110, D154, D155, D171, D193) |
| Start and stop | Logo splash while booting, crash note on the stick; shut down and restart always work, within 5 s. A fast start, aiming for under 15 s on the laptop: live-config runs only what the kiosk needs, one network service, no maintenance timers, sway without its debug log. After a power cut or crash the console comes back where the show was (song, scene, faders) for 30 minutes; the song goes on where the music is by now (Zyad, 27 Dec 2026). (D80, D87, D117, D192, D200) |

## The app

| Subject | Decision |
|---|---|
| Stack | Rust, egui; the 3D stage is realistic (`lc-stage3d`, wgpu) on a computer with a graphics card, and drawn with egui's painter without one or when the card is too slow. The engine runs in its own thread at 44 Hz behind one lock; a frozen screen never stops DMX. (D10, D25, D58, D59, D92) |
| Show files | Plain JSON building blocks: `.zhow` (venue and night) > `.zinger` (artist) > `.zong` (song) > `.zcene` (scene). Versioned; a show from a newer Zcenery opens with a warning and keeps the parts this one doesn't know when saved, and the version is raised only for changes older code would play wrong (D239); everything set up is saved; auto-save keeps 20 versions. (D7, D34, D48, D89, D102–D104, D239) |
| Fixtures | All of the Open Fixture Library (657 fixtures), with colour wheels; own types and swaps keep the scenes. (D8, D36, D51, D93, D98, D159) |
| Modes | 1 Scenery (the stage), 2 Build (scenes), 3 Live. Screen 1 shows, screen 2 is touched. A show opens in Build. Live shows a show clock with song and set time left and what is next on screen 2, and colour and position palettes as big buttons on screen 1, all by touch: big group buttons above them (groups named in Studio first; tap again for every fixture) and + Store colour / + Store position, named for you. (D28, D37, D65, D77, D81, D111, D144, D213, D214, D235) |
| Scenery | Room size, then trusses and scenery, then fixtures, in four views with snapping, metres, mirror, spread, measure and warnings. Fixtures hang under or on the legs of a truss, or stand. Patch with next free address; rig check; trusses are named and grouped by where they hang. (D32, D33, D35, D78, D91, D94, D112, D147, D162, D163, D166) |
| Build | Edit a scene with four pages (groups, colour, position, effects); a scene is the full picture. Top bar is tappable, with one colour picker and effects. Own groups, Blind with an audience picture, Undo for everything, Clear all, reset to the scene, dimming to 0 is a light out. Power and DMX planner. (D47, D68, D82, D113, D115, D120, D126, D127, D129–D131, D135, D136, D143, D161, D183) |
| Line-up | Shows are a festival line-up of artists, songs and scenes, not cue lists. The wing's faders play the song's scenes. Find, copy and paste, the playing row lit. Each song can carry notes for the operator, shown on the console while it plays. (D101, D105, D109, D114, D119, D121, D125, D133, D141, D142, D212) |
| Effects and tempo | 36 effects; one big Tap; every effect follows the tempo. Tapping is the only way to match the music: following the sound input, MIDI clock and timecode were removed to keep the code small (Zyad, 24 Dec). Specials per scene: effect specials, special scenes, and blackout except the door, each on its own fader. Live Effects tab (and Studio's scene editor, page 4): group, shape (chase, sine wave, fan, random), speed in beats, size; kept in the scene. No Ableton Link either. (D86, D96, D97, D99, D157, D158, D160, D169, D173, D176, D177, D184, D224) |
| Venue extras | Walk-in lamps on from start-up until the door button; a Haze button. Fog and haze: on/off timers per song and a limit in minutes per hour set per show (none by default), both set in Studio (song detail, event detail); they stop on blackout, when the show is over, when the console quits or restarts, and above the limit. (D84, D138, D227) |
| Paperwork | One PDF with patch sheet, lighting plot and running order. (D179) |
| Examples | Five example shows with made-up names and line-ups. (D108, D116, D139) |

## Zcenery Studio

| Subject | Decision |
|---|---|
| Studio | The same app as a desktop program for Mac, Windows, Linux and ARM, unsigned during the beta. A workspace for preparing a show (Scenery and Build; Live is its own program), with roles, Find anything (Ctrl+K), venue templates (a venue's rig, a new show there in one click), the library, an undo history list (click a step to go back to it), a start page instead of a pop-up, fixtures in 3D as built-in models that turn with a gizmo, GDTF and Open Fixture Library fixtures from a file or found online (GDTF Share with the user's own account; Studio only), notes for the operator per song (shown on the console when the song starts), a suggested starting scene per song from its BPM and energy, and the only way to make a USB stick, which shows what changed since the last stick first. No imports of patch lists, DJ playlists or audio files, no video recording and no merging of two people's edits: removed to keep the code small (Zyad, 24 Dec). (D175, D181, D185, D186, D188, D189, D194, D196, D201, D205, D209, D210, D212, D215) |
| Live on Windows | Zcenery Live also comes as a normal Windows program, in Studio's installer, next to the USB stick, which stays. It is its own program, not a tab in Studio, so the lights go on when Studio stops. Studio's Play live button opens the show in it; Studio waits while Live runs and then takes over what changed. (Zyad, 26 Dec 2026) |
| Studio layout | Calm by default: the line-up and tools in a strip under the 3D stage, Problems as a badge in the status bar (a click opens the list), the Cmd line only while a command is typed; View › Calm switches back to tools on the right. (D229) |
| Setting up Zcenery Live | Studio is the only way: one window for a computer's USB stick or a Raspberry Pi 5's SD card. Studio downloads the newest image from the public releases (the Pi's gzipped), checks it against SHA256SUMS, writes and checks the stick or card, and puts the show on it. (D186, D230) |
| 3D stage pieces | Every piece turns any way (a ring, 15° steps or any angle with Shift, or the degrees typed), resizes by dragging a side or its top, and stands on top of the stage deck under it (a riser on a deck, a chair on the riser; trusses, drapes and pillars on the floor). (D231) |
| Library in Scenery | In Scenery the left column is the library, not the line-up: search, My fixtures (imported or found online), set pieces and the built-in fixtures with pictures; a fixture hangs on the selected truss. Online search sits right in the add flow. (D232) |
| Generic or Online, own groups | The library column switches between Generic and Online (Open Fixture Library, GDTF Share once signed in). Groups are made and named in Studio (“Group the selection”, right-click to rename, refill or delete), so Zcenery Live gets them by name without typing on the on-screen keyboard. (D233) |
| Several at once | An “At once” count adds that many of one fixture in one tap: spread evenly over the truss, addresses one after the other, one undo, and as a named group when ticked. Also on the console’s Fixtures step. (D234) |
| Fixture personalities | Every fixture can get its own name, a colour and notes in Studio; Zcenery Live shows the name in that colour with the notes when it is selected, and the 3D stage numbers it in that colour. An Open Fixture Library .json dropped on Studio is imported like a .gdtf. No address-overlap warning (overlaps are sometimes on purpose) and no network sync (the console stays offline). (D236) |
| Own fixture profiles | Fixtures the Open Fixture Library lacks are written in its format in data/fixtures and built into the catalogue ahead of it: BeamZ LCB144 (150.563) and UKing ZQ02622 laser from their manuals; a mini LED spot (9ch) and mini LED wash (11ch RGBW) as a best guess, still to check on the real heads. Typing in Studio's library search lists these real fixtures too. (D237) |

## Website

| Subject | Decision |
|---|---|
| Show maker | Moved into Studio; the website page only points there and the library is read-only. (D74, D75, D90, D106, D128, D132, D187) |
| Library | Shows, artists and scenes shared like GitHub: everyone signs in with Google and nothing else, admins too (Zyad, 22 Dec 2026); no email address kept, stars, trending, versions, forks, teams of owners, reporting checked by plain code, an admin decides. Admins have one screen (admin.html) to look up every file, account and order, hide files, close accounts, and watch visitors and the server. (D145, D148, D150, D151, D153) |
| Languages | English and Dutch: nl/index.html (made from index.html by nl_index.py, which stops when an English text has no Dutch) and the legal pages in nl/legal/, with an EN/NL switch; the Dutch legal text is official (Zyad, 20 Dec). (D191) |
| Help | zcenery.nl/help (and /nl/help): help articles with a search, and Mail us buttons to info@ (which becomes a helpdesk ticket), so nobody leaves the site for help; Help replaces FAQ in the top bar. (D228) |
| Website | A Download Studio for Windows button (D223); the home page shows real Studio screenshots (site/assets/studio, the Polderpop example show); start.html walks from installing Studio to playing on the console, built by build.py from docs/marketing/pages, in English and Dutch; whats-new.html lists each week's new features in plain words. (D199, D202, D222, D223) |
| Hosting | The site on k3s at Hetzner with Terraform (about €15 a month), public since 20 Dec, built and deployed from Zyad's laptop; domain, DNS, mail and backups on Cloudflare. `make deploy` updates it in one step (D216); `make deploy-test` puts a change on a test copy at test.<host> first (D217); visitors are counted on our own server without cookies (D218); Cloudflare's CDN in front once the domain is set (D219). (D167, D168, D216–D219) |

## Way of working

| Subject | Decision |
|---|---|
| Changes | Each step is a pull request; it is merged once `make test` passes locally. GitHub Actions is off. (D9, D124) |
| Code | Fast builds, one version of each library; code in domain parts with readable names. (D140, D165) |
| Repo | One copy of each file; the HTML prototype and its website demo are retired; one short ARCHITECTURE.md; this file merged by subject; folders apps/, crates/, data/, brand/, docs/; the kit list only comes from the configurator; Rust in layers: domain, ports (lc-core), adapters (lc-store, lc-io); UI as shell, screens and lc-widgets; console and Studio are two apps (apps/console, apps/studio) on one lc-ui. (D178) |
| Beta | 6 to 8 Dutch founding testers after M5, before the announcement. (D172) |
