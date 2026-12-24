# Zcenery OS (Step 3a)

A Debian 13 (trixie) live image that boots straight into the Zcenery app (D54, D55).
Step 3a only boots from the .iso or a USB stick; installing to disk with A/B updates is Step 3b.

## How it starts

1. **greetd** starts on the first screen, with no login screen: `includes.chroot/etc/greetd/config.toml`.
2. It runs `includes.chroot/usr/bin/zcenery-session`, which starts **sway** as the `zcenery` user with the kiosk config `includes.chroot/etc/zcenery/sway.conf`: no bar, no keys, no desktop.
3. sway starts **`zcenery`** and puts the window "Zcenery" on screen 1 and "Zcenery screen 2" on screen 2.
4. If the app stops, sway stops and greetd starts everything again.
5. If sway can't use the graphics card (a virtual machine without 3D), it stops at once; `zcenery-session` then starts it again with software drawing.

| File | What it does |
|---|---|
| `build.sh` | Builds the .iso with live-build; the app binary is the only argument |
| `config/package-lists/zcenery.list.chroot` | Debian packages in the image |
| `config/hooks/live/0100-zcenery.hook.chroot` | Makes the `zcenery` user and turns on greetd |
| `config/includes.chroot/` | Files copied into the image as they are |
| `mac/start-zcenery.command` | Sets up and starts the VirtualBox machine on a Mac |

## Get the .iso

**Download it:** the newest image is always at [https://github.com/ta100rik/zcenery-releases/releases/latest](https://github.com/ta100rik/zcenery-releases/releases/latest) (`zcenery-live-amd64.iso`, `start-zcenery.command`, `SHA256SUMS`), and behind the website's Download button. The owner builds and publishes it with `make release` on their own computer, as a release named `build-<date>-<time>` (GitHub Actions is off, D124), so it can be a little behind `main`.

**Build it yourself:** `make iso` (Docker) puts `zcenery-live-amd64.iso` and `start-zcenery.command` in `vm/`. Every image gets a build number (when and from which commit), shown in the app under Settings. `make release` (= `bash os/release.sh`, needs the GitHub CLI) builds it here and publishes it as the download.

The first build takes a while. After that, only what changed is built again: cargo keeps its compiled crates, Debian packages stay cached, and when only the app changed its new build is swapped into the last image in seconds (the app sits next to the OS on the stick, D73). The wing's firmware (`firmware/`) is built along with the app and sits next to it, in `zcenery/wing`, so Settings can update the wing (D193). `make update` makes a signed update with a new app and wing firmware for consoles already out there: copy `vm/zcenery-update` to a USB stick and pick Settings › System › Update (D208). It needs the release key, made once with `zcenery-studio --release-key`. The whole OS image is only built again when something in `os/` changed. The OS image and the app build at the same time, each on every CPU core Docker gives them (in Docker Desktop: Settings ▸ Resources ▸ CPUs); the OS is packed with zstd on all cores, and the app goes into the image afterwards (D154). While both run, the OS build writes to `vm/os-build.log`.

**Onto a USB stick** (Mac or Linux): `bash os/write-usb.sh` (or `make usb`; no make or Xcode needed for the script) builds the image from your code and then writes it. `bash os/write-usb.sh file.iso` writes an image you already have. From the repo the image builds in the background while you pick the stick, type its name and give your password once (log in `vm/build.log`); writing starts by itself when it is ready (D155). It finds the newest image, lists only USB disks, asks you to type the disk's name, copies the stick's shows and logs to `~/Zcenery-backup-…`, then writes and ejects the stick.

To build it yourself: Debian 13, as root, `apt install live-build`, then
`cargo build --release -p lc-app && os/build.sh target/release/zcenery`.

## Try it in VirtualBox

**On a Mac**, the script does all of this: install VirtualBox, unzip the download, then in Terminal run
`bash ` followed by the path of `start-zcenery.command` (drag the file into the window), and press Enter.
It makes or fixes the machine **Zcenery**, starts it and turns on screen 2. Run it again after downloading a new .iso.

By hand:

1. **New** machine: type Linux, version Debian (64-bit), **4 GB** memory, 2 CPUs, no hard disk.
2. **Settings → Display**: graphics controller **VMSVGA**, **2** monitors, 128 MB video memory, 3D acceleration **off**.
3. **Settings → Storage**: put `zcenery-live-amd64.iso` in the optical drive.
4. Start it. In the window, open **View → Virtual Screen 2 → Enable** to see screen 2.

You should see the Zcenery start screen on screen 1 and "Screen 2" on screen 2, after about a minute.

## On a USB stick

Write the .iso to a stick with balenaEtcher, Rufus (DD mode) or `dd`, then boot the laptop from it.
If the laptop refuses the stick, turn Secure Boot off in its setup (Secure Boot is checked in Step 3b).

Every stick has a **Zcenery** drive (D79) that a Mac or PC opens straight after writing. Put `.zhow` show files in its **shows** folder; on the console they are in Show files › This console, and shows saved there land in the same folder. The console's log is in its **logs** folder.

Sticks written before D85 don't show the Zcenery drive on a Mac: write them again with `make usb` (your shows are kept). A `.zhow` file on any other USB stick (ExFAT or MS-DOS (FAT)) also works: plug it into the console and it is in Show files › USB (D84).

## Known limits (Step 3a image with the step 4 app)

- The live system still has Debian's own `user` account (password `live`), reachable on the other text consoles (Ctrl+Alt+F2). It is gone in Step 3b, which installs a fixed system.
- USB sticks are not mounted yet, so Show files says "No USB stick found" (Step 3b).
- With one screen (VirtualBox often shows only one), the app puts both screens in one window with a **Screen 1 / Screen 2** switch at the top, or press Tab. Settings › Screens can force One or Two.
- The wing isn't read yet: the faders, Go keys and programmer keys are on screen 2, and the computer keyboard works too (numbers, T = thru, @, F = full, S = store, U = update, H = highlight, Enter, Esc = clear, Ctrl+Z = undo, Space = Go).
- In a virtual machine without 3D (VirtualBox on a Mac can't turn it on) the screens are drawn by the processor, so they react more slowly than on the real laptop.
