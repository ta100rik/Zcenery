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

## 2. Open Studio

Studio opens on its start page: start a new show, open one, or pick a recent show, one of your venue templates or an example show. File › New show or example… brings you back to it. The toolbar shows the six steps to a finished show: Stage, Fixtures, DMX patch, Line-up, Scenes and Check. Each step gets a tick when your show has it.

![The Studio start page: New show, Open a show, recent shows and example shows.]({up}assets/showcase/s02-start-norole.jpg?v=20261224)

## Try it: your first set in 10 minutes

Never built a rig before? Follow these steps with the exact sizes below, and you have a small stage with six real lights and your first scene. Your screen looks just like the pictures, and the pink frames show where to click.

**1. Pick the room.** Click **New show**. You get an empty floor. Under **1 Room**, click **Small 10×6×4 m**: a room 10 m wide, 6 m deep and 4 m high.

![Studio with a new, empty show: the Room card with width 10.00 m, depth 6.00 m and height 4.00 m, and Small 10×6×4 m picked. On the left the library with In this show, Set pieces and the real lights.]({up}assets/start/01-room-027.jpg?v=20261224)

**2. Put down a stage.** Click **Next**, then **Stage deck** under **Set pieces** in the library. A deck of 4 × 2 m, 0.5 m high, lands in the middle of the room. Studio now shows four views: 3D, Top, Front and Side.

![The four views Top, Front, Side and 3D with a stage deck of 4 by 2 m, and its card with X, Z, width, depth and height.]({up}assets/start/02-deck-027.jpg?v=20261224)

**3. Hang a truss.** Click **Truss** in the library, then click on the Top view just behind the deck. A truss of 6 m goes up. Studio warns *Truss goes through the roof*: it is 5 m high and the room only 4 m. Click **−** next to Height until it says **3.00 m**.

![A 6 m truss behind the stage deck at a height of 3.00 m, shown in the Top, Front and Side views, with its card: length 6.00 m and height 3.00 m.]({up}assets/start/03-truss-027.jpg?v=20261224)

**4. Hang four real lights at once.** Set **At once** to **4** with **+**, and keep **Make them a group** on. Type **SlimPAR** in the search box at the top of the library and click **Chauvet DJ SlimPAR Pro QZ12** under **Static**. Then click the truss. Studio spreads the four pars evenly, gives each one the next free DMX address and knows all six channels of this light.

![The library with SlimPAR in the search box, At once set to 4, Make them a group ticked, and the Chauvet DJ SlimPAR Pro QZ12 under Static.]({up}assets/start/04-at-once-027.jpg?v=20261224)

**5. Name the group.** Studio asks for the group's name. Type **Back pars** and click **Save**. On the console you will pick these four with one button. The four pars are now in **In this show** at the top of the library, each with its own bin.

![The Rename window with the name Back pars. On the left, In this show lists the four SlimPAR Pro QZ12 pars.]({up}assets/start/05-group-027.jpg?v=20261224)

**6. Add a front truss with two moving heads.** Click **Truss** again and click in front of the deck, so its Z says **2.00 m**, and set its Height to **3.00 m** too. Set **At once** to **2**, select the new truss, search **Phantom 50** and click **Showtec Phantom 50 LED Spot** under **Moving heads**: one on each end. Name them **Front spots**. Tip: the four-squares button at the top right of the stage switches to one big 3D view.

![One big 3D view: the back truss with the four SlimPAR pars and the front truss with a Phantom 50 LED Spot on both ends, above the stage deck. In this show lists all six lights.]({up}assets/start/06-front-truss-027.jpg?v=20261224)

**7. Give them a colour.** Click **2 Build** at the top. Under **Own**, click **Back pars**, then the colour box in the selection bar. Pick **Blue** and **Full**. Then click **Front spots**, pick **White** and **Full**, and click **Done**.

![The Colour panel with the round colour picker, the colour swatches Red to White and Off, Half and Full. The selection bar shows the four back pars at blue, 100%.]({up}assets/start/07-colour-027.jpg?v=20261224)

**8. Save it as a scene.** Click **+** next to **Song 1** in the line-up. *Scene 1* is stored in the song, and every step in the toolbar has a green tick. Studio has put in Artist 1 and Song 1 for you: click them to give them real names and times.

![The line-up with New show, Artist 1, Song 1 and Scene 1, and the Scene 1 card. Every step in the toolbar has a tick and the status bar says No problems.]({up}assets/start/08-scene-027.jpg?v=20261224)

**9. Look at it like the audience.** Click **Audience** at the top right of the stage: you stand in the room and see the blue beams. Now make a second scene for the chorus, or add more songs.

![The 3D stage seen from the audience: the back truss with four blue beams from the SlimPAR pars, between the two truss legs.]({up}assets/start/09-audience-027.jpg?v=20261224)

## 3. Build the stage

In **1 Scenery** you build the venue: first the room in metres, then the trusses and scenery, then the fixtures from the Open Fixture Library. Each fixture gets the next free DMX address and its own 3D model; select one to turn it or slide it along its truss with its handles. A fixture that isn't in the list? **Library › Find fixtures online** searches 2,301 fixtures from 217 brands in the Open Fixture Library and the QLC+ fixture library, without an account: type a name, or browse by brand or by type of light. Sign in to GDTF Share for the makers' own GDTF files too, or import a **.gdtf** file yourself.

Working in the same venue again? **File › Save as venue template…** keeps its rig, and the next show there starts from the start page with one click. No time to build it? Open an example show or take a venue from the Library menu.

![Studio in 1 Scenery: the room, trusses and fixtures on the 3D stage, the In this show list of every light on the left, and the Room card with its width, depth and height below.]({up}assets/showcase/s03-scenery-027.jpg?v=20261224)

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

![The Set up Zcenery Live window: Computer: USB stick or Raspberry Pi 5: SD card, then 1 the show, 2 Zcenery Live, the console software, with Download Zcenery Live, 3 the USB stick, and Write the stick.]({up}assets/start/10-setup-live.jpg?v=20261224)

## 8. Start the console and play

1. Plug the stick into the console laptop and start it from the stick: pick the stick in its boot menu (often F12, F9 or Esc). If it refuses, turn Secure Boot off.
2. Zcenery starts straight into the console. Tap **Open a show** and pick your show from the stick.
3. Connect your lights: open **Settings › DMX outputs** to find your USB interface, or turn on Art-Net or sACN.
4. Go to **3 Live** and pick the first song: its scenes are on the faders. Press **Go** (or space) for the next scene, and the next-song key when the song is over.

![Zcenery Live, screen 2: the scenes of the song on the faders, the big Tap, and the clock with the time, song left, set left and the next song.]({up}assets/showcase/l05-faders.jpg?v=20261224)

Changed something on the console during the show? The changes travel back on the stick, and Studio shows who changed what.

Stuck somewhere? Read the [FAQ](index.html#faq), look in [Help](help.html) or [tell us what doesn't work](help.html#mail): that's how Zcenery gets better.
