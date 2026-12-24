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
3. Start Studio and pick who you are (DJ or artist, event or festival maker, venue technician, lighting designer).

**Mac, Linux and Raspberry Pi:** during the beta, testers get these installers from us. [Mail us](#mail) to join the beta. On a Mac, the first start shows a warning: open Studio once, then go to **System Settings › Privacy & Security** and click **Open Anyway**.

**What you need:** a Mac, a Windows or Linux PC, or a Raspberry Pi 4 or 5 for Studio, and a USB stick of 8 GB or more for the console (everything on it is erased). More in [Getting started](start.html).

</details>

<details class="help-item" markdown="1">
<summary>How do I make the USB stick for the console?</summary>

The console software, **Zcenery Live**, runs from a USB stick. Studio makes that stick for you.

1. Plug in a USB stick of **8 GB or more**. Everything on it is erased.
2. In Studio, click **Write USB stick…** in the toolbar.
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
4. **Mode:** the fixture's channel mode (for example 8-channel or 16-channel) must match the one in Studio.
5. **Art-Net/sACN:** the console laptop and the node must be on the same wired network and universe.
6. **Blackout:** make sure blackout isn't on and the grand master is up.

Still dark? [Mail us](#mail) the fixture model, the interface and a photo of the fixture's display.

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
