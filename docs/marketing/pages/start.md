---
title: Getting started
description: From installing Zcenery Studio to your show running on the console, in eight steps. About an hour for a first small show.
---
# Getting started

From installing Zcenery Studio to your show running on the console, in eight steps. Plan about an hour for a first small show.

**What you need**

- A computer for Studio: a Mac, a Windows or Linux PC, or a Raspberry Pi 4 or 5.
- A 64-bit Intel or AMD laptop for the console. Nothing is installed on it.
- A USB stick of 8 GB or more. Everything on it is erased.
- Your lights, and a way to send DMX: an Enttec DMX USB Pro, an Art-Net or sACN node, or the console's own DMX port.

## 1. Install Zcenery Studio

Studio runs on Intel and Apple Silicon Macs (.dmg), Windows (setup .exe), Linux (.deb or AppImage) and the Raspberry Pi 4 or 5 (arm64 .deb). On Windows, [download Studio for Windows](https://github.com/ta100rik/zcenery-releases/releases/latest/download/zcenery-studio-setup.exe). For the other systems, beta testers get the installers from us during the beta: [mail us](help.html#mail) to join.

The beta installers aren't signed yet, so the first start shows a warning. **Mac:** open Studio once, then go to System Settings › Privacy &amp; Security and click **Open Anyway**. **Windows:** on "Windows protected your PC" click **More info**, then **Run anyway**.

## 2. Tell Studio who you are

At the first start Studio asks whether you are a DJ or artist, an event or festival maker, a venue technician or a lighting designer. The toolbar then shows the steps to a finished show for your role, and each step turns green when it is done. You can change your role later in View › Role.

![Studio asks: Who are you? DJ or artist, Event or festival maker, Venue technician, or Lighting designer.]({up}assets/showcase/s01-role.jpg?v=20261224)

Then Studio opens on its start page: start a new show, open one, or pick a recent show, one of your venue templates or an example show. File › New show or example… brings you back to it.

![The Studio start page: New show, Open a show, recent shows and example shows.]({up}assets/showcase/s02-start.jpg?v=20261224)

## 3. Build the stage

In **1 Scenery** you build the venue: first the room in metres, then the trusses and scenery, then the fixtures from the Open Fixture Library. Each fixture gets the next free DMX address and its own 3D model; select one to turn it or slide it along its truss with its handles. A fixture that isn't in the list? **Library › Find fixtures online** searches the Open Fixture Library and the makers' own GDTF files on GDTF Share, or import a **.gdtf** file yourself.

Working in the same venue again? **File › Save as venue template…** keeps its rig, and the next show there starts from the start page with one click. No time to build it? Open an example show or take a venue from the Library menu.

![Studio in 1 Scenery: the room, trusses and fixtures on the 3D stage, the library of set pieces and fixtures on the left, and the Room card with its width, depth and height below.]({up}assets/showcase/s03-scenery.jpg?v=20261224)

## 4. Add the line-up

Add the artists with their times, and the songs for each artist.

## 5. Make the scenes

In **2 Build** you pick a song, select fixtures by group, give them a colour, a position or an effect, and save the scene. Scenes are stored per group, so they work in any venue. Not sure where to start? Under a song's notes, pick an energy (Calm, Medium or High) and press + for a suggested first scene, or use **Show › Suggest scenes for songs without scenes** for every empty song. Lasers, hazers, strobes and blinders are left alone. The notes box is for the operator: "blinders on the drop". The 3D stage shows each scene as it will look.

![Studio in Build: the 3D stage on top, and the line-up under it with the artists, songs and scenes on a timeline.]({up}assets/showcase/s07-build.jpg?v=20261224)

![Editing a scene in Studio: page 2 Colour with the round colour picker and colour swatches, and the 3D stage in pink.]({up}assets/showcase/s09-colour.jpg?v=20261224)

Have a look at **Power &amp; DMX** too: it shows the watts and amps per circuit, and turns red where a breaker would trip.

## 6. Check for problems

The **Problems** badge in the status bar at the bottom (*No problems* when all is well) opens the list that points out overlapping DMX channels, fixtures past channel 512 and songs without scenes, and warns when a circuit would trip or run over 80 % of its breaker with every fixture at full. Click a problem to go there. When it says *No problems: this show is ready for a USB stick*, you are ready.

## 7. Write the USB stick

Plug in the USB stick and click **Set up Zcenery Live…** in Studio's toolbar and keep **Computer: USB stick**. At step 2, *Zcenery Live, the console software*, click **Download Zcenery Live**: Studio gets the newest version, checks it, and keeps it for your next stick. Studio only lists USB sticks, never the disk your computer runs from, and asks you to type the stick's name and your computer's password.

The first step shows what changed since the show on the stick, or since the last stick Studio wrote: fixtures, the patch, the stage and the line-up down to each scene. Studio then keeps a copy of the shows already on the stick, writes the image, reads every byte back, and puts your show in the stick's **shows** folder.

![The Set up Zcenery Live window: Computer: USB stick or Raspberry Pi 5: SD card, then 1 the show, 2 Zcenery Live, the console software, with Download Zcenery Live, 3 the USB stick, and Write the stick.]({up}assets/showcase/s15-setup-live.jpg?v=20261224)

## 8. Start the console and play

1. Plug the stick into the console laptop and start it from the stick: pick the stick in its boot menu (often F12, F9 or Esc). If it refuses, turn Secure Boot off.
2. Zcenery starts straight into the console. Tap **Open a show** and pick your show from the stick.
3. Connect your lights: open **Settings › DMX outputs** to find your USB interface, or turn on Art-Net or sACN.
4. Go to **3 Live** and pick the first song: its scenes are on the faders. Press **Go** (or space) for the next scene, and the next-song key when the song is over.

![Zcenery Live, screen 2: the scenes of the song on the faders, the big Tap, and the clock with the time, song left, set left and the next song.]({up}assets/showcase/l05-faders.jpg?v=20261224)

Changed something on the console during the show? The changes travel back on the stick, and Studio shows who changed what.

Stuck somewhere? Read the [FAQ](index.html#faq), look in [Help](help.html) or [tell us what doesn't work](help.html#mail): that's how Zcenery gets better.
