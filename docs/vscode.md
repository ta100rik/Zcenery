# Working on Zcenery in VS Code

The repo has VS Code ready in [`.vscode/`](../.vscode): the extensions to install, the build, test
and run tasks, and the debugger. Everything works on Windows, a Mac and Linux, without `make`.

## Once, on a new computer

1. Install [VS Code](https://code.visualstudio.com/), [Git](https://git-scm.com/),
   [Rust](https://rustup.rs/) (1.95 or newer; on Windows rustup also asks for the
   Visual Studio C++ Build Tools: say yes), [Node.js 22.6+](https://nodejs.org/) and
   [Python 3](https://www.python.org/downloads/) (on Windows tick *Add python.exe to PATH*).
2. Open the repo: **File › Open Folder…** and pick the `zcenery` folder (the one with
   `Cargo.toml`). Say *Yes, I trust the authors*.
3. VS Code asks *Do you want to install the recommended extensions?*: click **Install**
   (or Extensions › filter *@recommended*). They are:

   | Extension | For |
   |---|---|
   | rust-analyzer | Rust: completion, errors while you type, F12 jumps to a definition |
   | CodeLLDB | The debugger behind F5 |
   | Even Better TOML | `Cargo.toml` and the other `.toml` files |
   | Raspberry Pi Pico | The wing's Picos: picotool, flashing |
   | Python | The website build and `firmware/make-uf2.py` |
   | Error Lens | Shows errors on the line itself |

4. **Terminal › Run Task…** and run the four *Setup* tasks once: *Pico target for Rust*, *cargo-packager*,
   *website Python packages*, *server npm packages*.

The first Rust build takes a few minutes (it builds every library once); later ones are quick.

## The buttons

| What | How |
|---|---|
| Build everything | **Ctrl+Shift+B** |
| All checks, the same as `make test` | **Terminal › Run Test Task** (or Run Task › *All checks*) |
| Any other task | **Terminal › Run Task…**, then pick it by name |
| Debug the console app or Studio | **F5**, pick it in the Run and Debug panel's list |
| Run or debug one test | Click *Run Test* or *Debug* above a `#[test]` in the code |
| Jump to where something is defined | **F12** (back: **Alt+←**); every place it's used: **Shift+F12** |
| Find a file / a function | **Ctrl+P** / **Ctrl+T** |

The tasks (`.vscode/tasks.json`):

| Task | Runs |
|---|---|
| Build everything | `cargo build --workspace` |
| Studio: build Windows installer | `cargo packager -p lc-studio --release -f nsis`, into `target/studio/` (run *Setup: cargo-packager* once first) |
| Studio: build Microsoft Store package | `apps/studio/msix/build-msix.ps1`, into `target/studio/` (needs the Windows SDK) |
| Run: console app | `cargo run -p lc-app` (= `make run`) |
| Run: Zcenery Studio | `cargo run -p lc-studio` (= `make run-studio`) |
| Run: website with its server | `npm start` in `apps/server`, on http://localhost:8080 (stop: the bin icon in the terminal) |
| All checks (make test) | the five *Test* tasks below, one after another |
| Test: Rust format check · clippy · Rust tests | `cargo fmt --check` · `cargo clippy --locked --all-targets -- -D warnings` · `cargo test --locked` |
| Test: Rust tests of one crate | `cargo test -p <crate>`, you pick the crate |
| Test: website · server | `node --test apps/web/tests/*.test.mjs` · `npm run check` and `npm test` in `apps/server` |
| Format all Rust code | `cargo fmt` (saving a `.rs` file formats it too) |
| Website: build | `python apps/web/build.py` |
| Wing firmware: build UF2 | `cargo build --release` in `firmware/`, then `firmware/make-uf2.py` |

## Wing firmware

*Wing firmware: build UF2* puts, for each board (bootloader, fader-module, programmer), into
`target/wing/`:

- `<board>.uf2`: hold BOOTSEL while plugging the Pico in, then drag the file onto the
  `RPI-RP2` drive. The bootloader goes on first (see [`firmware/README.md`](../firmware/README.md)).
- `<board>.elf`: for `picotool load`, the same files as `make wing-firmware`.
- `programmer.bin`, `fader-module.bin`: what the console sends to the wing, byte for byte the same
  as `make wing-firmware` makes.

## Good to know

- Errors from a build or test show in the **Problems** panel (Ctrl+Shift+M); click one to jump
  to the line.
- rust-analyzer checks with clippy when you save, so you see the same warnings as `make test`.
- Windows, *cargo is not recognized*: VS Code was open while Rust was installed. Close it
  completely and open it again.
- Windows, a build asks for `gcc`: Rust is on its GNU version. Switch once with
  `rustup default stable-x86_64-pc-windows-msvc`; that one uses the C++ Build Tools.
- On Windows the debugger uses Rust's MSVC build; breakpoints and stepping work, some values
  show less neatly than on Linux.
- Nothing above needs Docker. Only the OS images, the USB stick and publishing a release
  (`make iso`, `make pi`, `make usb`, `make release`) do, because the console runs Linux: run them
  on Linux or a Mac, or in WSL on Windows. They have no task here.
