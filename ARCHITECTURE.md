# Architecture

Zcenery is one repository with four things in it: the console app (Rust), the live USB image it
boots on, the website with its server, and the infrastructure that hosts the website. Decisions
behind each part are in [`docs/decisions.md`](docs/decisions.md) (D-numbers).

| Folder | What it is | Built or run with |
|---|---|---|
| [`apps/console/`](apps/console) | Zcenery Live: the `zcenery` program the console boots into, and a Windows program in Studio's installer | `make run` |
| [`apps/studio/`](apps/studio) | `zcenery-studio`: Zcenery Studio for Mac, Windows, Linux and Pi | `make run-studio`, `make studio` |
| [`apps/web/`](apps/web) | The website (`site/`), its tests and build script | `make site`, `python3 apps/web/build.py` |
| [`apps/server/`](apps/server/README.md) | Node/TS server for the website: library, accounts | `make site`, `apps/server/Dockerfile` |
| [`crates/`](crates) | The Rust libraries the console is built from | `make test` |
| [`firmware/`](firmware/README.md) | Pico firmware for the fader wing (fader module, programmer), on `crates/lc-wing` | `cd firmware && cargo build --release` |
| [`data/examples/`](data/examples) | Example shows, used by the app, the website and the tests | |
| [`os/`](os/README.md) | Debian live image (and Raspberry Pi image) that boots into the app | `make iso`, `make usb`, `make pi` |
| [`infra/`](infra/README.md) | Demo on k3s at Hetzner, company DNS/mail/backups on Cloudflare | `make demo`, `make company` |
| [`brand/`](brand) | Brand guidelines, poster and social card sources | `python3 apps/web/build.py render` |
| [`docs/`](docs) | Product, decisions, look and feel, data model, Studio, marketing texts | |

## The console app

Layers (ports and adapters). Arrows point inwards, to the layer a crate depends on:

```text
apps                   apps/console  apps/studio
                                 └──┬──┘
driving adapter                   lc-ui ──► lc-widgets ──► lc-stage3d
                                     │
adapters          lc-store ──┐       │       ┌── lc-io
                             ▼       ▼       ▼
application                  lc-core (ports + engine loop)
                                     │
domain                       lc-engine ──► lc-model
```

| Layer | Crate | Job | Rule |
|---|---|---|---|
| Domain | `lc-model` | Show files (`.zhow`, `.zinger`, `.zong`, `.zcene`), fixture types, the Open Fixture Library catalogue | No I/O, no UI |
| Domain | `lc-engine` | Programmer, line-up of scenes, specials, effects, tap tempo; merges everything into DMX universes | No I/O: time is passed in, so all of it is unit-tested |
| Application | `lc-core` | The ports (`ShowStore`, `DmxOut`, `WingPort`), the 44 Hz engine loop that uses them, and `WingLink` (what the fader wing's faders and keys do) | Only traits and the loop; no files, network or screen |
| Adapter | `lc-store` | `FileStore`: shows, versions, blocks and settings on disk (internal or USB stick) | Implements `ShowStore` |
| Adapter | `lc-io` | DMX out (Art-Net, sACN, Enttec DMX USB Pro, Open DMX USB), the fader wing over USB MIDI (and a simulated wing): as files on Linux, through the system on Windows and macOS | Implements `DmxOut`, `WingPort`; knows nothing of shows |
| Shared | `lc-wing` | The wing's messages and board logic (`no_std`), used by the console and by the Pico firmware in `firmware/` | No I/O, no allocation |
| Driving | `lc-ui` | `shell/`: the app, windows, saving, dialogs, keys, settings types. `shared/`: screens both apps show (screen 1, screen 2, line-up, Settings). `console/`: Live. `studio/`: Studio's menus, library, USB stick, import, profile | Talks to the disk only through `ShowStore` |
| Driving | `lc-widgets` | Small reusable components, like React: look and buttons (`theme`), icons, colour picker, on-screen keyboard, 3D stage | Gets what it shows as arguments; never sees the app's state |
| Driving | `lc-stage3d` | Draws the 3D stage realistically on the graphics card: detailed models, materials, soft shadows, beams. Its models and textures come from the website's stage (`apps/web/site/assets/stage`); the lights and furniture made for it are in `models/` | Knows nothing of shows: `lc-widgets` tells it which things stand where and which lamps burn |
| Driving | `apps/console` (`lc-app`), `apps/studio` (`lc-studio`) | `main()`: starts `lc-ui` as the console or as Studio | Nothing else |

The domain and `lc-core` run anywhere, without a screen, disk, clock or hardware; a test can plug in fake ports.

### At run time

- The **engine** runs in its own thread at a fixed 44 Hz behind one mutex. Each tick:
  playback of the scenes, programmer, effects, grand master, then DMX frames per universe.
- The **screens** lock the engine once per frame to send a command and read what to draw.
  They draw 30 pictures a second. Studio rests at 4 a second once nothing has moved for a
  second (no key, mouse or finger, the stage stands still, no song plays); Live never rests
  (`lc-ui` `shell/pace.rs`).
- The **output thread** sends the last frames about 40 times a second. If the screens freeze,
  output keeps going: a frozen screen never means a blackout.
- Merging per attribute: intensity is highest-takes-precedence (HTP), everything else is
  latest-takes-precedence (LTP); the programmer wins while it holds a value.

## The live USB image

`os/` builds a Debian live image with live-build in Docker. It boots to greetd, which starts sway
in kiosk mode with the app on two screens (`zcenery-session`, `zcenery-screens`). The stick has a
**Zcenery** data partition for shows and logs (`zcenery-data`), and udev starts `zcenery-usb` for
USB devices. Installing to disk and A/B updates are on hold: the console stays a live USB (D69).

## The website and server

The website is plain HTML and ES modules, with no build step. It runs without a server too;
then the library is off. `apps/server/` serves the same folder and adds:

- `/api/library` and `/api/account`: shared shows, artists and scenes, with accounts (D145, D148); `/api/sign-in`: single sign-on with Google (`sso.ts`)
- a check of reported library files by plain code (`moderate.ts`); an admin decides

There is one copy of each shared file: the fixture catalogue
(`apps/web/site/assets/ofl.json`) is read by the app, the website and the server.

## Checks

`make test` runs what CI would: `cargo fmt`, `clippy -D warnings`, `cargo test`, the website and
demo tests in a real browser (Playwright), and the server's type check and tests. GitHub Actions is
off; the checks run locally before each merge.

All tests of a crate live in one folder at the crate root, `tests/`, next to `src/`, with the
same sub-folders as `src/`. The tests of `src/stage/plan.rs` are in `tests/stage/plan.rs` (of a
`mod.rs`: `tests/stage.rs`; of `lib.rs`: `tests/lib.rs` or `tests/lib/`). The code file ends with
`#[cfg(test)] #[path = "../../tests/stage/plan.rs"] mod tests;`, so the tests still see its private
parts. `autotests = false` in the crate's Cargo.toml keeps cargo from treating these as separate
test programs. `cargo machete` must find no unused library. No crate has examples in its doc
comments, so `doctest = false` keeps `cargo test` from starting rustdoc nine times; the two apps
have `test = false` because `main()` only starts `lc-ui`.
