# Zcenery beta pack

*For our first beta testers (D172). Thank you for trying Zcenery!*

> **Please keep it private** until we announce Zcenery. This is an early test version: **keep your normal lighting desk connected and ready** during every show. Switching back should take one DMX cable or one Art-Net setting.

## 1. What you need

- A **64-bit Intel or AMD laptop or PC** that can start from USB (8 GB RAM recommended). Apple Silicon Macs can't start the console (Studio runs on them, and on a Raspberry Pi 4 or 5). Raspberry Pi 5 support is coming and in testing (once a release has the Pi image, Studio downloads it and writes the SD card for you): if you have a Pi 5 and want to help test it, tell us. At its first start the Pi checks its screens, DMX interface and touch panel and tells you what's missing; send us `logs/selfcheck.txt` from the card with your feedback.
- A **DMX interface**: Enttec DMX USB Pro or Open DMX USB, or an Art-Net or sACN node on a network cable. No interface? Ask us, we can lend one.
- Your fixtures.
- Optional: a **second screen**. Any monitor works: use it with the mouse and keyboard. A touchscreen works too; for touch, connect its **USB data cable as well as the video cable**: power alone gives no touch.
- No wing or fader module is needed. Everything works with keyboard, mouse and touch; the faders and keys appear on screen.

## 2. Get the stick

**Easiest:** you get a Zcenery USB stick from us. Skip to step 3.

**Make one yourself** with the image file (`zcenery-live-amd64.iso`) we send you:

1. With Zcenery Studio installed (step 3b), let Studio write it: **USB stick › Make a USB stick** checks your show, writes the image, checks every byte and puts your show on the stick. Or write it to a USB stick of at least 8 GB with **balenaEtcher** (Mac, Windows, Linux) or **Rufus in DD mode** (Windows). Everything on the stick is erased.
2. After writing, a Mac or PC shows a drive called **ZCENERY** on the stick. Its **shows** folder is where your show files go.

**Mac without an Intel chip, or just a quick look?** Run it in VirtualBox on a Mac with `start-zcenery.command` (we send it with the image). Good for learning, not for a show.

## 3. Start Zcenery

1. Plug in the stick (and the second screen and DMX interface), then turn the laptop on and open its **boot menu**: usually **F12**, **F9** or **Esc** right after power on.
2. Pick the USB stick. Zcenery starts on its own: screen 1 on the laptop, screen 2 on the second screen.
3. Does the laptop refuse the stick? Turn **Secure Boot** off in its setup (BIOS/UEFI) and try again.
4. Nothing is installed on the laptop. To go back to your normal system, shut down, take the stick out and start again.
5. Screens the wrong way round, or touch on the wrong screen? **Settings › Screens & wing** shows your monitors: swap them, or pick which monitor the touch panel belongs to.

**If the power goes out:** start again from the stick and the console comes back where the show was (song, scene and faders). Every start also puts a backup of your shows in the stick's **backups** folder; the last 10 are kept. Show broken or gone? For 10 seconds after the start, tap **Restore…** at the bottom of the screen (or press R) to open an earlier backup or version.

**Keys:** press **F1** at any time to see all keyboard shortcuts. Hold or right-click any icon to see its name.

## 3b. Plan at home: Zcenery Studio (optional)

Zcenery Studio is a workspace for preparing your show on your own **Mac, Windows or Linux** computer (Intel or Apple Silicon Mac, Windows, Linux, or a Raspberry Pi 4 or 5 with 64-bit Raspberry Pi OS): build the stage, the fixtures, the line-up and the scenes at home, then let Studio make the console's USB stick with your show on it (**USB stick › Make a USB stick**, with the image file we send you) and open the show on the console. On Windows, download it from the website (**Download Studio for Windows**); for the other systems we send you the installer (and each new version, for now: Studio will offer updates itself later): a `.dmg` for Mac, a setup `.exe` for Windows, a `.deb` or AppImage for Linux, and an arm64 `.deb` for the Pi (install it with `sudo apt install ./` and the file name). On older graphics chips Studio switches to OpenGL by itself.

The beta installers aren't signed yet, so the first start shows a warning:

- **Mac:** double-click Zcenery Studio once and close the warning. Then open **System Settings › Privacy & Security**, scroll down and click **Open Anyway** (shown for about an hour after the warning), and enter your password. After that it opens normally.
- **Windows:** on "Windows protected your PC", click **More info**, then **Run anyway**.

Studio opens on its start page. The toolbar shows the six steps to a finished show (Stage, Fixtures, DMX patch, Line-up, Scenes, Check); a step gets a tick when your show has it. The show is a tree on the left, the 3D stage is in the middle, and the **Problems** list below points out things like overlapping DMX channels or songs without scenes: click one to go there. Before it writes a stick, Studio checks the show: errors in Problems stop it, so the stick never gets a broken show. It only lists USB sticks, never your computer's own disk, asks you to type the stick's name and your computer's password, and keeps the shows that were on the stick on your computer. Check the channels of your fixtures in **Build › Power & DMX**. **Who changed what:** open **File › History and author key…** once and make your author key with your name; back it up to the USB stick with a PIN of 6 digits or more. From then on every Save is signed, and the **Versions** list shows who changed what and when; open any version to go back. The console keeps its own Stores and Saves in the show's history on the stick: **Bring in from the USB stick** takes them into Studio. The **Library** menu finds venues, artists and scenes from others to take into your show; to share your show or an artist, sign in under **Settings › Zcenery profile** first. Went wrong a few steps back? **Edit › Undo history** lists your last steps: click one to go back to just before it (Ctrl+Z still undoes one step). Press **Ctrl+K** to find any fixture, song, scene or menu item by name. **View › Console preview** shows exactly what the stick will show on the console.

Studio is for preparing only, so it has Scenery and Build but no Live: play the show on the console, or on Windows with **Play live** (new in 0.2.8, not tried with a real DMX interface or a second monitor yet). To make a scene, pick a song and click **New scene**: the lights are on the left, their colour, position or effect on the right. To give it moving light, choose **Effects** and take a ready-made one or tap **Make your own effect** and build it step by step. The 3D view runs it straight away. Own effects haven't run on real lights yet, so tell us what yours do. Please tell us how it works for you, with the same questions as in step 5.


**Fixtures not in the list?** In Studio, **Library › Find fixtures online** searches 2,301 fixtures from 217 brands in the Open Fixture Library and the QLC+ fixture library without an account (by name, brand or type of light), plus GDTF Share (the makers' own files; sign in with your own free gdtf-share.com account), or import a `.gdtf` file. Writing a stick, Studio first shows what changed since the last one. No idea where to start on a song? **Show › Suggest scenes** gives every empty song a first scene from its BPM; change any of them with a click on its picture. Working in the same venue more often? **File › Save as venue template…** keeps its rig; the next show there starts from Studio's start page with one click.

## 4. What to test first

Try these in order; each takes 10–20 minutes. Don't worry if you get stuck: that is exactly what we want to hear about.

1. **Look around.** On the start screen, open the **Example show**. Switch between **1 Scenery**, **2 Build** and **3 Live** at the top. Press **Go** and watch the 3D stage.
2. **Your own stage.** Start from scratch. In 1 Scenery: set the room size, place your trusses, then add **your own fixtures** (search by brand and model) and give them their DMX address.
3. **Light comes out.** In **Settings** (gear icon), pick your DMX interface (or Art-Net/sACN), then check that every fixture responds: the **rig check** lights them one by one. Fixtures with RDM on an Enttec DMX USB Pro? Try **Settings › DMX outputs › Find fixtures on universe 1**: it's new and only tested on a simulated line, so tell us what it finds. During the show a **⚠ fixtures** chip in the top bar opens a health list (errors, temperature, lamp hours, fixtures that stopped answering): also new, so tell us if it shows what you expect.
4. **Make a scene.** In 2 Build: select fixtures, pick a colour and a position, add an effect, store it as a scene.
5. **Build a night.** Add an artist, a song and a few scenes in the line-up.
6. **Play it.** In 3 Live: play your scenes on the faders, use **Go**, tap the big **Tap** pad along with the music, and try a **special**: a special scene, and a blackout special that keeps only your door lights on (tap its fader to turn it on, tap again for the scene). Got a fog or haze machine? Give a song a fog timer and check that it stops by itself on blackout and at the end of the show.
7. **Check the power.** In 2 Build, open **Power & DMX**: do the watts per truss and the supply match what your venue really has? Tell us where they're off.
8. **Save and move.** Save your show, shut down, start again and open it. Pull the power cable during a song (not at a real show): does it come back where you were? Copy the `.zhow` file from the ZCENERY drive to your computer. In Show files, also save the show's **paperwork PDF** (patch sheet, lighting plot, running order) and print it: does your crew have what they need?
9. **A real show or rehearsal**, with your normal desk standing by.

## 5. Send us feedback

Send it straight to Zyad, the way you already talk (message or email), after every session or show. Answer these five questions, short is fine:

1. What did you run (kind of show, how many fixtures, which interface)?
2. What worked well?
3. Where did you get stuck, or reach for your normal desk?
4. Did anything go wrong on stage (wrong light, freeze, blackout)? Around what time?
5. From 1 to 10: would you use it again for this kind of show?

**Please attach, if you can:**

- **The log:** put the stick in a Mac or PC and open the ZCENERY drive. `logs/log.txt` is the last start, `logs/log-before.txt` the one before. If something went wrong, send the log of that start before you start Zcenery again.
- **Your show file** (`.zhow` from the `shows` folder), if the problem is about your show.
- A **photo or short video** of the screen helps a lot.
- The **build number**, shown in Settings.

Zcenery itself never goes online and collects nothing. We only see what you send us. We keep your answers to improve Zcenery and delete them when you ask.

## 6. What happens next

- Every two weeks we check in for a few minutes.
- What you find goes to the top of our to-do list. You get a new stick or image when there is a fix or a new milestone (the fader wing works with the console in software; it gets its hardware test when the parts arrive). Updates can also come as one signed file on a USB stick that the console installs itself (Settings › System), going back to the old version if the new one won't start.
- At launch, we'd love to name you as a founding tester, **only if you want to**.

Thank you for helping make light design accessible to more people.
