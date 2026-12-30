---
title: Help
description: Answers about Zcenery Studio, the USB stick, DMX, updates and the fader wing. Can't find yours? Mail us.
---
# Help

Quick answers, right here. Can't find yours? [Mail us](#mail).

<div class="help-find"><input id="help-find" type="search" placeholder="Search help, e.g. USB, DMX, update" aria-label="Search help" autocomplete="off"></div>

<div class="help-list" markdown="1">

<details class="help-item" markdown="1">
<summary>How do I install Zcenery Studio?</summary>

Zcenery Studio is the free app where you prepare your show and make the USB stick for the console.

**Windows**

1. Download **[Studio for Windows](https://github.com/ta100rik/zcenery-releases/releases/latest/download/zcenery-studio-setup.exe)**.
2. Run the setup file. The beta isn't signed yet, so Windows shows *"Windows protected your PC"*. Click **More info**, then **Run anyway**.
3. Start Studio: it opens on its start page with New show, Open a show and the example shows.

**Mac, Linux and Raspberry Pi:** during the beta, testers get these installers from us. [Mail us](#mail) to join the beta. On a Mac, the first start shows a warning: open Studio once, then go to **System Settings › Privacy & Security** and click **Open Anyway**.

**What you need:** a Mac, a Windows or Linux PC, or a Raspberry Pi 4 or 5 for Studio, and a USB stick of 8 GB or more for the console (everything on it is erased). More in [Getting started](start.html).

</details>

<details class="help-item" markdown="1">
<summary>How do I make the USB stick for the console?</summary>

The console software, **Zcenery Live**, runs from a USB stick. Studio makes that stick for you.

1. Plug in a USB stick of **8 GB or more**. Everything on it is erased.
2. In Studio, click **Set up Zcenery Live…** in the toolbar and keep **Computer: USB stick**.
3. At step 2, *Zcenery Live, the console software*, click **Download Zcenery Live**. Studio gets the newest version and checks it.
4. Pick the stick, type its name and your computer's password when asked, and click **Write the stick**.

Studio only lists USB sticks, never the disk your computer runs from. It reads every byte back to check the stick and puts your show in the stick's **shows** folder.

**It fails or the stick isn't listed?** Try another USB port or stick, and make sure no other program has the stick open.

</details>

<details class="help-item" markdown="1">
<summary>The console laptop won't start from the USB stick</summary>

1. Plug the stick into the laptop **before** you turn it on.
2. Open the boot menu while it starts: often **F12**, **F9** or **Esc** (on some laptops F2 or F10). Pick the USB stick.
3. If the laptop refuses the stick, turn **Secure Boot** off in its BIOS/UEFI settings.
4. The laptop must be a 64-bit Intel or AMD machine. Apple Silicon Macs can't start the console (they can run Studio).

Zcenery starts straight into the console. Nothing is installed on the laptop: remove the stick and restart to get your normal system back.

Still not starting? [Mail us](#mail) the laptop's brand and model.

</details>

<details class="help-item" markdown="1">
<summary>My lights don't respond</summary>

Check these in order:

1. **Is DMX on?** On the console, open **Settings › DMX**. Pick your USB interface (for example an Enttec DMX USB Pro), or turn on **Art-Net** or **sACN** for a network node.
2. **Cables and power:** the fixtures have power, and the DMX cable runs from the interface to the first fixture and on from fixture to fixture. A terminator on the last fixture helps on long lines.
3. **Addresses:** each fixture's DMX address on its own display must match the address in Studio. Studio's **Problems** list warns about overlapping channels and fixtures past channel 512.
4. **Mode:** the fixture's channel mode (for example 8-channel or 16-channel) must match the one in Studio. Change it in Studio with **DMX mode** on the fixture's card.
5. **Art-Net/sACN:** the console laptop and the node must be on the same wired network and universe.
6. **Blackout:** make sure blackout isn't on and the grand master is up.

Still dark? [Mail us](#mail) the fixture model, the interface and a photo of the fixture's display.

</details>

<details class="help-item" markdown="1">
<summary>How do I select, aim, rename or delete a light in Studio?</summary>

- **Select:** click a light on the 3D stage, or in the **In this show** list at the top of the library column. **Ctrl+click** or **Shift+click** adds a light or takes it out again.
- **Aim a light without motors:** select it in **1 Scenery** and use **Tilted** on its card (5° a tap) and **Turned**. It works for several lights at once.
- **Rename:** double-click a light, a set piece, an artist, a song, a scene or a group, type the new name and press Enter. Escape cancels.
- **DMX mode:** a real fixture with more than one mode has a **DMX mode** list on its card. Pick the same mode as on the light's own display. Your scenes stay.
- **Make a generic light real:** a generic light (from **Generic** in the library, or from an older show) has a **Real fixture** list on its card. Pick the real light it should be. Select several first to change them all at once.
- **Delete:** press **Delete**, right-click and pick the red bin, or click the bin on the light's row in **In this show**. **Ctrl+Z** brings it back.

</details>

<details class="help-item" markdown="1">
<summary>How do I make or change a scene?</summary>

1. In Studio, go to **2 Build**, click a song in the line-up and click **New scene**.
2. Pick lights on the left: a group, or click them on the 3D stage.
3. On the right, choose **Colour**, **Position** or **Effects**. A light that gets a colour goes on by itself.
4. Click **Save scene**, or **Save and next** to go on with the next scene.

To change a scene, click its picture. To only look at it, click it in the line-up: it shows on the 3D stage, not on your real lights.

**An effect should follow another beat?** Every effect has its own **Tap**. Without one it follows the show.

</details>

<details class="help-item" markdown="1">
<summary>Can I play a show on Windows, without a USB stick?</summary>

Yes, from Studio 0.2.8. Studio's installer also brings **Zcenery Live** as a Windows program. Click **Play live** in Studio's toolbar, or start Zcenery Live from the Start menu. Studio waits while Live runs, and takes over the changes when you close it.

Before a show: pause Windows Update, switch on Do not disturb, close other programs and plug in the charger.

This is new: it hasn't run with a real DMX interface or a second monitor yet. The USB stick stays the safest way to play a show.

</details>

<details class="help-item" markdown="1">
<summary>How do updates work?</summary>

**Studio** checks for a new version by itself, shows what's new, and installs only after you say yes. Every update is signed by Zcenery; Studio refuses a file that isn't.

**The console** never goes online. To update it, write a new USB stick with Studio (it downloads the newest Zcenery Live), or use a signed update file on a stick. If an update goes wrong, the console goes back to the previous version.

All versions are listed on [GitHub releases](https://github.com/ta100rik/zcenery-releases/releases).

</details>

<details class="help-item" markdown="1">
<summary>Frequently asked questions</summary>

**Is everything really free?** Yes. No feature is ever locked behind a licence, a dongle or a brand of hardware.

**Do I need the wing (fader panel)?** No. A laptop, a DMX interface or Art-Net node and a few fixtures are enough; the faders and keys appear on screen.

**Which laptop do I need?** Any 64-bit Intel or AMD laptop or PC that can start from USB. A touchscreen helps; for touch on screen 2, connect its USB cable too. A Raspberry Pi 5 image is in testing.

**Will it erase my laptop?** No. Zcenery runs from the USB stick; restart without it to get your normal system back.

**Does it need the internet?** No. No account, no cloud, no telemetry. The console never goes online; it uses the network only for Art-Net and sACN.

**How is Zcenery built?** With Claude, an AI assistant by Anthropic. Zyad decides what gets built and checks the results; a change is merged only once its tests pass.

</details>

</div>

<p class="help-none" id="help-none" hidden>Nothing found. Mail us below.</p>

## Mail us {#mail}

Write to **info@zcenery.nl**, in English or Dutch. Pick a topic:

<div class="help-mail">
<a class="btn btn-primary" href="mailto:info@zcenery.nl?subject=Question">Question</a>
<a class="btn btn-ghost" href="mailto:info@zcenery.nl?subject=Problem">Problem</a>
<a class="btn btn-ghost" href="mailto:info@zcenery.nl?subject=Hardware%20or%20order">Hardware or order</a>
<a class="btn btn-ghost" href="mailto:privacy@zcenery.nl?subject=Privacy">Privacy</a>
</div>
