# Look and feel (Step 2)

The software prototype is retired: the app itself is the look and feel now. The hardware in 3D is the website's [`configurator.html`](../../apps/web/site/configurator.html). Open them in any browser. It is a **demo of the look and the workflow only**; the real app is Rust (egui + wgpu), see D10.

## 1. Principles

| Principle | What it means in practice | ISO 25010 link |
|---|---|---|
| **Dark first** | Near-black background, no white areas. Bright colour only where something is active, so the screens don't light up the operator in a dark venue | Interaction capability |
| **Touch first** | Every target at least 10 mm (≈ 38 px on the laptop, 44 px on the 15.6"). No hover-only functions. Mouse is optional (D-requirement) | Interaction capability |
| **Every action three ways** | Touch, physical key/encoder, or keyboard and mouse all send the same `Command` (see class diagram), so nothing is touch-only. Every screen works with a keyboard and a mouse too (D156): F1 or the keyboard icon shows all keys | Interaction capability, Maintainability (DRY) |
| **Colour means function** | Fixed colour per function (table below), same on screen, on the wing LEDs and in the 3D view | Interaction capability |
| **Pictures before words** | Scenes, effects and blocks show a small live animation (one beam per fixture) of what they do. Reading takes longer than recognising an image (D30) | Interaction capability |
| **Nothing hides output state** | Status bar always shows outputs and whether the programmer holds values | Reliability, Safety |

## 2. Colours

Follows the brand ([`brand/guidelines.md`](../../brand/guidelines.md)): 80 % dark, 15 % text, 5 % colour.

| Token | Hex | Used for |
|---|---|---|
| `--bg` | `#0A0D14` | Background (brand Ink) |
| `--panel` / `--panel2` | `#121826` / `#1A2233` | Panels, cards (brand Night / Panel) |
| `--line` | `#2A3448` | Borders, dividers |
| `--ink` / `--dim` | `#E8ECF4` / `#8A94A8` | Text / secondary text (brand Haze / Mute) |
| `--brand` | `#38D4F2` | Signal Cyan: active tab, selected executor, focus |
| `--led` | amber → magenta → cyan | The thin status strip on top of screen 1 |
| `--sel` | `#FF3D81` | **Selected fixtures** (brand Beam Magenta) |
| `--prog` | `#ff6262` | **Values in the programmer**, Store armed, errors |
| `--cue` | `#45d98c` | **Cues and cue executors**, active cue |
| `--fx` | `#c38cff` | **Effects** |
| `--sky` | `#9BD7FF` | **Haze and DMX universes** (light cyan-blue, so it never looks like amber Go) |
| `--grp` | `#5aaaff` | **Groups** |

## 3. Type

- Brand fonts, all SIL Open Font Licence (free to ship with the OS): **Space Grotesk** for headings, buttons and keys; **Inter** for UI text; **JetBrains Mono** for the command line, DMX addresses and `.zcene` names.
- Logo: the brand mark (Z of a fader, a beam and the floor) in the header and as the tab icon; the horizontal logo with "Build your scene." on the start screen.
- Sizes: 13 px (labels), 15 px (body), 17–18 px (values, headings). Numbers use tabular figures so they don't jump while changing.

## 4. Screen layout

### Screen 1: laptop (13.3", 1920×1080, touch)

```text
┌ status: mode · Zcenery · [show name ▸ Show files] · Programmer · DMX 1 ● DMX 2 ● sACN ● · clock ┐
│ [3D stage] [Line-up] [Fixtures*] [Outputs]                              │ Now          │
│ [Basics][Own][Trusses] [+] [1 All] [2 Spots] [3 Washes] … ◂ scrolls ▸   │              │
│                                                                         │ playing:     │
│                    main view (3D stage by default)                      │  cue list,   │
│                                                                         │  effect, …   │
│                                                                         │ GM · program │
└ Cmd 101 thru 106 @ 50▌                                   feedback message ─────────────┘
```

\* Fixtures only in 1 Scenery. No Cue lists tab; the groups bar is one row per category (D111).

**Two screens, two jobs (D77).** Screen 1 is the **show screen**: what is happening, to look at. The **Now** panel on the right always shows everything that plays (the song and its scene with a picture of the stage, and the running effects), the grand master, the programmer and the selection. Screen 2 is the **operation screen**, where you touch the most: everything you make or change is there, so nothing is configured on two screens.

### Screen 2: 15.6" (1920×1080, touch, D27), right above the faders

```text
┌ Selection │ ◐ │ ↔ │ ↕ │ ● colour │ beam ┐  ← top bar: Dimmer, Pan, Tilt, one colour cell (colour and saturation, D161), Zoom (D44)
├ ◀ Artist · Song ▶                                            ┤  ← the song on the wing
├ 1 Scene │ 2 Scene │ 3 Scene │ 4 Scene │ 5 Scene              ┤  ← scene tiles, same order as the
│ (each tile: colours, move, effect, a picture of the stage)   │    physical faders (D119, D125)
└──────────────────────────────────────────────────────────────┘
```

### The wing

`Page keys │ 4 × fader modules found × (name · level · motor fader · Go · Back · Flash) │ 6 encoders │ keypad`

The OS detects the fader modules while it runs: clip one on or unplug it and its 4 strips appear or disappear (D44). With **no wing connected**, the same wing is shown on screen 2 as an on-screen wing; with a wing connected it is hidden. In the prototype, **⧉ Own window** under screen 2 opens screen 2 in its own window, to drag to a second monitor; closing it brings screen 2 back.

Go, Back and Flash are icons, in the normal key colour: ▶ Go, ⏮ Back (previous cue), ⚡ Flash. The same Go and Back icons are used on screen 2 and in the Cue lists tab.

Keypad: `7 8 9 Thru / 4 5 6 @ / 1 2 3 Full / 0 + Group Store / Update Delete Highlight Undo / Clear ◀ ▶ Enter`. All function keys are icons (D44): Thru ⇥, Full ●, Group (dots in a box), Store (arrow into a tray), Update ↻, Delete (bin), Highlight ☀, Undo ↶, Clear ⊗, Enter ↵. The name and keyboard shortcut show on hover and in the screen-reader label. Encoders are icons too.

**Keyboard and mouse (D156).** The same keys in the app and the prototype; F1 (or `?`, or the keyboard icon next to Settings) shows them all:

| Keys | Does |
|---|---|
| Ctrl 1 · 2 · 3 | Scenery · Build · Live |
| Ctrl O · Ctrl , · Ctrl S · Ctrl Z | Show files · Settings · save now · Undo |
| F2 – F5 | Screen 1's tabs: 3D stage, line-up, fixtures, outputs |
| F7 – F10 | Screen 2's pages, left to right (Build's four while a scene is edited, Live's three) |
| Space · N · Shift N | Go · next song · song before, on every page |
| / | Tap the beat (D157) |
| ↑ ↓ (Shift: ×10) · Ctrl ← → ↑ ↓ | Dimmer · pan and tilt of the selection |
| Wheel, or ↑ ↓, over a knob, attribute or fader | Turns that one |
| Right-click | The same as holding (long press) |
| Tab (one screen) | Screen 1 or 2 |

The programmer keys (digits, T F G S U H B, Enter, Backspace, Esc, Delete, ← →, Page Up/Down) stay as they were (D46). Keys work in whichever window has them.

**On-screen keyboard (D164).** A text field that gets the focus opens a keyboard at the bottom of its screen; a number field opens a number pad. Above the keys: one hand (left/right), key size, and hide, as icons. Hold a key for its digit or accents; slide on the space bar to move the cursor; two spaces end a sentence. A real keyboard hides it until the next field.

## 4b. Three modes: Scenery → Build → Live (D28)

The mode switch sits top left on screen 1 and is numbered, because this is the order you work in.

| | 1 Scenery | 2 Build | 3 Live |
|---|---|---|---|
| Goal | Set up the physical show | Design the looks | Play the show |
| Screen 1 | 3D stage with tools (D33): add, move, rotate, delete pieces; hang, move and delete fixtures. Fixtures tab: + Spot / + Wash, patch with overlaps in red | 3D stage: tap fixtures to select, drop looks on them; executor slots along the bottom. The rig is fixed | 3D stage: orbit and select only |
| Screen 2 | The card of the selected piece (size, rotate, delete) or fixture (position on the truss, universe, DMX address) on top, then the **Scenery library** and the **Fixture library** (D36) per category | Four pages in the order you work (D65): **1 Groups**, **2 Colour** (with intensity), **3 Position**, **4 Effects**. Effects in two taps (D77): pick a kind (Intensity, Colour, Movement, Beam, or **Mine**), tap a preset; the selection runs it. Running effects are listed with Stop/Start, Speed, Size, Spread, Shape and **Keep as preset** | Encoder bar, executor tiles with live previews, tabs Executor / **Magic sheet** (D29) |
| Frame colour | Blue | Cyan | Red ("on air") |

Rules:
- Everything physical is done in Scenery; Build and Live never move, add or delete things (D28).
- Scenery is built in three steps (D163): **1 Room** (its width, depth and height), **2 Trusses & scenery**, **3 Fixtures**. In step 2 the stage shows four views of the same size: 3D, Top, Front and Side; tap a view's name to see it alone, again for all four (D166). Step 2 starts from a ready-made stage if you like; Spread evenly and Mirror work on the selection; the ruler tool (M) measures; Audience shows the stage as the audience sees it; Undo takes back any stage edit; warnings in red point at what can't be right. Front and Side show metres up the wall, so floor, roof and side are plain to see; drag a truss up there to set its height. Pieces snap to the grid and to each other's edges (a guide line shows it); ← → ↑ ↓ nudge the tapped piece 25 cm, Shift 5 cm.
- Fixtures hang on trusses (D32): **under** it, or on its **left or right leg** at a height (D78), seen from the audience; a fixed fixture on a leg shines across the stage. Moving, rotating or resizing a truss moves its fixtures. A truss that still holds fixtures can't be deleted.
- A new fixture gets the biggest free gap on the truss and the next free DMX address in its universe. Overlapping addresses show in red in the patch.
- Tap or drop a fixture on a truss to hang it, anywhere else to stand it on the floor or on a stage deck (it then points up). Hazers and fog machines always stand. Drag a fixture to move it between trusses and the floor. Fixtures without pan/tilt point at a fixed angle, fixtures without colour mixing have a fixed white.
- **Drag** a look block onto a fixture: applies to that fixture, or to the whole selection if that fixture is selected. Onto empty stage: applies to the selection.
- **Drag** an effect onto the stage or a fixture: it runs in the programmer on those fixtures, and goes into the scene when it is stored (D125).
- **Tap** any block: applies it to the current selection, or adds the piece or fixture (quick on touch).
- Colours, positions and intensity go into the programmer (red), exactly like encoders and keys: one path (DRY).
- The magic sheet is a real top view: scenery outlines plus every fixture in its live colour.

## 4d. Start screen (D37)

The console opens on a start screen with three big choices, so nobody lands in a half-loaded show:

| Open a show | Example show | Start from scratch |
|---|---|---|
| Opens the Show files dialog (internal, USB stick, computer) | Koningsdag-2027: two trusses, 17 fixtures, cues and effects | Empty floor, opens in 1 Scenery |

Below the cards: the most recent shows with an Open button. The Show files dialog has a "Start screen" button to come back.

## 4c. The hardware wing (D31)

See [`configurator.html`](../../apps/web/site/configurator.html): an interactive 3D model with an exploded view and the **console configurator** (D41): choose screens, fader and key modules, DMX and Ethernet, then get the order list (CSV, PDF) and the printed parts, checked against the Bambu P1S bed (256 mm). Modules snap together with clips and one link cable each (D42).

| Module | Size (mm) | Holds |
|---|---|---|
| Side cap | 60 × 250 | Plain end cover (D45) |
| Fader module (1–6) | 152 × 250 | 4 motor faders, 12 keys, LED strip, Pico + ADC + motor drivers |
| Key module (0–4) | 76 × 250 | 12 keys, own Pico |
| Programmer module | 230 × 250 | 6 encoders, 24-key pad (D38), 2 page keys, front USB-A (D45); always the rightmost module, only one; rear: 1× XLR (DMX universe 1), RJ45 (optional), USB-C (data to the laptop + charging it), HDMI, USB-C power in (the one power cable, D49) + switch. Extra universes: USB DMX interfaces in the laptop (D43) |
| Screen housing | 370 × 225 | 15.6" touchscreen on two legs, above the faders; wider than the P1S bed, so printed in two halves |
| Laptop cradle | 2 × 165 × 120 | EliteBook x360 in stand mode, above the programmer |

## 5. Main workflows (all in the prototype)

| Task | Touch | Keys |
|---|---|---|
| Select fixtures | Tap in 3D stage, Fixtures list or a group chip | `101 Thru 106 Enter`, `Group 2 Enter`, ◀ ▶ |
| Set a value | — | Turn an encoder, or `@ 50 Enter`, `Full` |
| Store a scene | Store, then tap a scene tile | `Store`, then a Go key or `Store 6 Enter` (into scene 6); `Store Enter` adds a scene |
| Play back | Tap a scene tile | Fader up, Go, Flash; Next song / Song before on the master |
| Change page | — | Page keys: the next 11 scenes of the song |
| Clear | — | `Clear` ×3: command line → selection → programmer |
| Change a stored scene | — | Set values, then `Update`: merged into the scene that plays |
| Delete a scene | — | `Delete`, then its Go key or `Delete 6 Enter` |
| Find fixtures | — | `Highlight`: the selection goes to open white until you press it again |
| Undo | — | `Undo` or Ctrl+Z: the last 30 changes to the programmer and its effects |
| Add, move, delete on the stage | 3D toolbar (Select, Move, Rotate, Delete, Add) | Over the 3D view: `Q` `G` `R` `X`, `Shift+A`, `Esc` cancels |
| Save / open a show | Tap the show name in the status bar | — |

## 6. 3D stage

- Fixtures hang on a truss; each beam is drawn as a light cone plus a real light pool on the floor, in the fixture's colour, zoom, pan and tilt.
- Drag to orbit, scroll/pinch to zoom, tap a fixture to select only it (yellow ring), double-press to add it to the selection or take it out (D127).
- **Tools like Blender (D33)**, Scenery only: a toolbar on the left of the 3D view. Select taps to select, Move drags pieces or fixtures along and between trusses, Rotate turns a piece 90° (fixtures turn with pan/tilt), Delete removes the selection, Add opens a menu and the next tap places the item. The keys only act while the pointer is over the 3D view, so they never clash with the command line.
- The 3D view **reads** the engine's snapshot for drawing; its tools send `Command`s like every other input (D25).

- **Work light** (button top right of the 3D view, all modes): lights up the room and shows every fixture's number, so dark trusses and fixtures are easy to see. Off by default, so looks are judged in a dark room.

## 6b. Show files (D34)

- Tap the show name in the status bar: name, **Save internal**, **Save to USB**, a list per location with Open and Delete (tap twice), and **Import / Export .zhow** for a computer.
- A `.zhow` file is JSON with `format: "zcenery-show"` and a `version`. A newer version, another format or a damaged file is refused with a clear message instead of half-loading.
- A show opens with nothing playing and every scene fader at 0, so nothing jumps on stage; the grand master comes back where it was. An old show's cue lists open as songs of the artist "Cue lists" (D125).
- In the prototype "internal" and "USB" are browser storage; on the console they are the `shows` folder on the Zcenery stick (D79) and any other stick.
- In the prototype it is built with three.js for speed of demoing; in the app it will be wgpu (D10).

## 7. Not decided yet (feedback welcome)

Nothing open right now: keypad (D38) and languages (D39) are decided.

## 6. Review round (D45–D51)

- **Hold to see a name** (D46): hold any key or icon for half a second and its name shows; help sentences are now an icon and a word or two.
- **Groups** (D47): **+** after the group chips makes a group from the selection; `Store Group Enter` does the same on the keys.
- **Auto-save** (D48): a cloud icon in the status bar; Show files lists the last 20 versions with **Restore**.
- **Settings** (D50): gear icon in the status bar, big tiles: Language (English, Nederlands; D134), Wing, DMX, Network, Update.
- **Reset** (D136, D143): an eraser at the end of the top bar, red while the programmer holds anything; one tap clears it all so the scene that plays shows, or, while editing a scene, takes it back to how it is stored. Undo brings the change back. Dimming to 0 is a light out: effects stop lifting those lamps (D135).
- **Scene faders** (D142): the fader of the scene that plays shows 100 % after Go and takes the scene down to 0.
- **Venue pieces** (D147): curtain (deep red drape), chairs (rows of grey seats), bar (dark wood counter, light top), table, FOH desk and pillar, next to deck, truss, LED wall, stairs, speakers and performer.
- **Made by** (D151): Show files names the designer of a show that came from the website's library. The console has no online functions (D152).
- **Walk-in lamps** (D138): a door on the wing under Page and Haze, amber while they are on (from start-up); + makes the selection the walk-in lamps.
- **Line-up rows** (D137): a person for an artist, a note for a song, a stage in a beam for a scene.
- **Blind** (D126, D129): eye-slash in the top bar (key B). The stage keeps playing without the programmer; the 3D view gets an amber frame, a small picture of what the audience sees (open eye), and the Now panel says Blind.
- **Fixture import** (D51): **Import** tile at the end of the Scenery fixture library.
- **Without the console** (D52): laptop + screen 2 + Enttec. In the prototype, press − under the wing until no wing is connected: the wing moves onto screen 2, the Enttec sends universe 1 (Outputs tab, Settings › DMX) and the DMX 2 light goes off.
- **One screen** (D53): Settings › Screens › **One + switch** puts a Screen 1 / Screen 2 switch at the top; only one screen shows at a time. The OS does this by itself when it finds one display. The configurator's **No console** choice lets screen 2 be your own monitor or none.
