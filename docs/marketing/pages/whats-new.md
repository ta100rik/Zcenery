---
title: What's new
description: What's new in Zcenery, the free lighting console, every week in plain words.
---
# What's new

Every week, the new things in Zcenery in plain words, newest week first. Everything here is built and passes our automated tests. Things marked *coming* are not ready yet. The fader wing works in software but hasn't been tested on real hardware yet: that comes when the parts arrive. New here? Start with [Getting started](start.html).

## Week of 28 December 2026 to 3 January 2027

### Studio 0.2.8

- **Make a scene on one screen.** The lights are on the left, their colour, position or effect on the right. **New scene** starts one, a click on a scene's picture edits it, and **Save and next** goes on with the next scene. A light that gets a colour goes on by itself.
- **Make your own effects.** Build an effect from up to 16 steps. In each step you pick the position, colour, brightness or zoom, and on the arrow between two steps how the lights get there. Point moving lights by dragging their beam on the 3D stage, and keep the position or the whole effect for later. Not run on real lights yet.
- **Tap per effect.** Every effect can keep its own beat, so a strobe can follow another beat than a wave.
- **See a scene before you play it.** Click a scene in the line-up and it shows on the 3D stage. Your real lights stay as they are.
- **A line-up that is easier to read.** Scene bars have the colour of the scene, one button fits the picked song to the screen, and a bar you drag says where it lands.
- **A realistic 3D stage.** Detailed people, trusses and lights, soft shadows and beams in the haze, in Studio and in Zcenery Live. Studio picks a quality that fits your graphics card; without one you get the simple drawing.
- **Icons on every step,** and a green check when a step is done. On a small screen the steps show only their icons.
- **Studio rests** when nothing moves, so it asks much less of your computer.
- **Your own group names** in scenes: a scene names the group you made, not an automatic one with the same lights.

### Zcenery Live

- **Also as a Windows program.** Studio's installer now brings Zcenery Live along. **Play live** in Studio opens your show in it, and it also has its own line in the Start menu. Not tried with a real DMX interface or a second monitor yet, so the USB stick stays the safest way to play a show.
- **After a crash the song goes on where the music is.** Live counts the time it was away and catches up with the scenes it missed. Tested on Linux; not on Windows or from the USB stick yet.

## Week of 21 to 27 December 2026

### The console

- **Start with a Behringer X-Touch (0.2.5).** The cheap way to start: the X-Touch or X-Touch Compact's 8 motor faders play the song's scenes and its main fader is the master. SELECT, SOLO and MUTE are Go, Flash and Back, ◀◀ ▶▶ change the song and BANK the page. The Compact needs Mackie Control mode (hold the first SELECT key at power-on). The Zcenery wing is the upgrade, and wins when both are plugged in. Tested on a simulated X-Touch so far.

### Studio 0.2.7

- **14 real lights built in.** The library starts with real lights from Showtec, Chauvet DJ, Martin, Eurolite, Robe, cameo, ETC and Stairville: six moving heads, six static lights and two effects. They work offline. The generic ones are folded away under Generic.
- **Real fixture:** on a generic light's card, pick the real light it should be. Select several first and they all change at once, with one undo.
- **Real lights in the examples:** the Koningsdag and Polderpop example shows use real lights now, with the same places, scenes and line-up.
- **Delete it your way.** Press Delete, right-click, or click the red bin: every delete in Studio is the same bin now. Ctrl+Z brings it back.
- **In this show:** a list of every light in your show, at the top of the library column. Click one to select it on the stage, Ctrl+click to add more.
- **DMX modes:** a real fixture's card has a DMX mode list. Change one light, or several at once, and your scenes stay.
- **Aim lights without motors:** tilt and turn pars and other fixed lights in Scenery, one or several at once. The 3D beam follows.
- **Double-click to rename** lights, set pieces, artists, songs, scenes and groups.

### Studio 0.2.6

- **2,301 fixtures online, no account needed.** Find fixtures online now searches the Open Fixture Library and the QLC+ fixture library: 2,301 fixtures from 217 brands. Browse every brand, or every type of light (moving heads, LED pars, lasers, strobes and more). Sign in to GDTF Share for the makers' own files on top.
- **No role question.** Studio opens straight on its start page, with the same six steps for everyone.
- **Fixes from our own customer test:** a smaller room shrinks the stage, pieces go flush against a wall, a truss shows its height dot, and the work light lights the floor.

### Simpler

- **Less to learn:** we took out what you can do without. Studio no longer imports DJ playlists, patch lists or audio files, no longer records the 3D stage as a video and no longer merges two people's work. The history of every Save stays.
- **One way to match the music: Tap.** Tap along and every effect, special and song follows. Following the sound input, MIDI clock and timecode are gone. A scene that started on timecode now waits for Go.
- **A simple on-screen keyboard:** letters, numbers and symbols, without emoji and word suggestions.

### The website

- **The code is open:** the source code of Zcenery is now public on [GitHub](https://github.com/ta100rik/Zcenery).
- **Price and parts:** the configurator now looks like the home page, and its next page shows the open price of your console, line by line, with the parts list. Ordering comes later.

## Week of 14 to 20 December 2026

### Zcenery Studio: prepare the show at home

- **A start page** instead of a pop-up: start a new show, open a recent one, try an example show, or start from one of your venue templates.
- **Venue templates:** save a venue's rig once, and the next show there starts with one click.
- **Real 3D fixtures:** every kind of fixture has its own model, and a moving head pans and tilts on the 3D stage. Turn or slide a fixture with its handles.
- **Find fixtures online:** search the Open Fixture Library and the makers' own GDTF files on GDTF Share, or import a .gdtf file yourself. Studio only: the console stays offline.
- **See what changed** since the last USB stick before Studio writes a new one.
- **Suggested scenes:** Studio suggests a first scene for each song from its BPM and an energy you pick. Show › Suggest scenes fills every song that has none yet; lasers are always left out.
- **Operator notes:** write notes in a song's detail, like "blinders on the drop". The console shows them while the song plays.
- **Song length and BPM** from the DJ's audio files: drop them on Studio. *Removed again on 24 December.*
- **Bring a DJ set:** import a rekordbox, Traktor, Serato or VirtualDJ playlist and every track becomes a song on the line-up. *Removed again on 24 December.*
- **Undo history:** see your last steps and click one to go back to it.
- **Power warnings:** the Problems list tells you when a circuit would trip its breaker.
- **The library** moved into Studio: find venues, artists and scenes, and share your own.
- **Who changed what:** every Save is signed, so you can go back to any version and merge two people's work scene by scene. *Merging was removed again on 24 December.*
- **Effects in Studio scenes:** on page 4 Effects of the scene editor, Shape on a group: pick a group, a shape, how it moves, the beats and the size, then Add to scene. The 3D view runs it right away and Save keeps it in the scene.
- **Fog and haze in Studio:** set a song's Fog and haze timer (seconds on, seconds off, output) in its detail; Studio shows the full-output minutes per hour. The event detail has an optional Fog and haze limit, off by default, from 1 to 60 minutes.
- **Zcenery Live in one click:** when Studio writes a USB stick, it downloads the newest Zcenery Live (the console software) itself and checks it.
- **A calmer Studio:** the line-up and the tools sit under the 3D stage and show up only when you need them; Problems is a badge in the status bar, and the command line appears only while you type.
- **Coming: set up a Raspberry Pi 5 (in testing).** Studio already has the button: once a release has the Pi image, Studio downloads it and writes the SD card for you. No other tool needed.
- **Free 3D handles (Studio 0.2.3).** Turn any piece in any direction, resize it by dragging, and stand things on top of a stage deck.
- **Hang several at once (Studio 0.2.3).** Add several of the same fixture in one go: Studio spreads them evenly on the truss, gives them DMX addresses one after another, and can make them a group right away. The console's Fixtures step can do it too.
- **Groups and a library switch (Studio 0.2.3).** Make and name your own groups in Studio for Zcenery Live, and switch the fixture library between Generic and Online.
- **Your own name, colour and notes per fixture (Studio 0.2.3).** Zcenery Live shows them too. Studio also imports an Open Fixture Library <b>.json</b> file you drop on it, next to <b>.gdtf</b>.
- Studio runs on Mac, Windows, Linux and the Raspberry Pi 4 or 5.
- **Updates:** Studio checks for a new version and installs it only after you say yes. Every update is signed with our own release key.

### The console

- **Back after a power cut:** after a crash or a power cut the console comes back where the show was: the song, the scene and the faders.
- **Show backups:** every start puts a copy of your shows on the stick, and the last 10 are kept.
- **Restore:** for 10 seconds after the console starts, a Restore button opens an earlier backup or version of your show instead of the last one.
- **Screen setup:** swap your screens, or pick which one the touch panel belongs to.
- **Find RDM fixtures:** on a DMX USB Pro line the console lists the fixtures it finds, patches the new ones and points out address clashes; one tap moves a fixture to a free address. Tested on a simulated line so far.
- **Fixture health:** during the show the console asks RDM fixtures about errors, temperature and lamp hours, and notices when one stops answering. A ⚠ chip in the top bar opens the list. Nothing in it stops the show. Tested on a simulated line so far.
- **Timecode follows the backing track:** with LTC on the audio input the console jumps to the right song and cue by itself. If the signal drops, the clock runs on for 10 seconds, then stops and you go on by hand; timecode takes over again when it is back. *Removed again on 24 December.*
- **Fog and haze timers:** each song can switch fog or haze on and off at set times, at the level you pick. You can set a limit per hour to keep the room clear (there is none by default). Fog and haze stop by themselves on blackout, at the end of the show, above a set limit and when the console quits or restarts.
- **Copy a whole truss (Studio 0.2.5).** Select a truss, press Ctrl+C and Ctrl+V (or use the Edit menu): the copy comes with its fixtures and new DMX addresses, on a free spot next to it.
- **Show clock:** screen 2 shows the time, what's left of the song and the set, and the next song.
- **Palettes in Live:** big colour and position buttons.
- **Palettes and groups by touch (0.2.5).** Live › Palettes gets big group buttons and "+ Store colour" and "+ Store position" pads, so it works without a keyboard. Groups you name in Studio show up there.
- **Effects in Live:** pick a group, a shape (chase, sine wave, fan or random), a speed in beats that follows the tempo, and a size. Several effects can run at once.
- **Follows the DJ's tempo:** plug in a DJ mixer, a controller or a USB-MIDI cable and the console follows its MIDI clock. It goes before Tap and Follow the music, and when the clock stops the last tempo stays. The Tap pad shows MIDI and the BPM. *Removed again on 24 December.*
- **A faster start-up.**
- **Raspberry Pi self check** (Pi image, in testing): at its first start the Pi checks its screens, DMX interface and touch panel, and tells you what's missing.
- **Updates from a USB stick:** install a signed update from a USB stick. If the new version won't start, the console goes back to the old one.

### The fader wing (software)

- **It works with the console:** it learns the order of its modules when you press Go on each.
- **A test page for builders** that moves every motor, lights every key and shows every fader.
- **No jumps:** a fader whose motor fails never makes the lights jump. It only takes over once your hand brings it to the level.
- **Firmware updates from the console** over USB, no computer needed.

### This website

- **In Dutch:** the whole site, including the legal pages.
- **[Getting started](start.html):** from installing Studio to the show running on the console.
- **Real Studio screenshots** on the home page.
- **Download Studio for Windows** from the home page. Windows may warn you the first time: the beta installer isn't signed yet.
- **Share your console build:** the configurator's Copy link opens the same console and kit list for anyone.
