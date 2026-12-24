//! A Behringer X-Touch or X-Touch Compact as the console's faders (D238): the cheap way to
//! start before a Zcenery wing.
//!
//! The X-Touch speaks Mackie Control (MC) over USB MIDI. The X-Touch Compact must be put in
//! MC mode once: hold the first SELECT key while switching it on, then choose "MC".
//! This file only translates: Mackie Control messages in become the wing's own events
//! ([`lc_wing::midi::Event`]), and the wing's motor and light commands become Mackie Control
//! messages out. Everything else (what a fader plays, motors, pick-up) is the same code as
//! for the wing, in `lc_core::wing`.
//!
//! | X-Touch | Mackie Control | Zcenery |
//! |---|---|---|
//! | Faders 1 to 8 | pitch bend, channels 1 to 8 (14 bits) | scene (then special) faders |
//! | The main fader | pitch bend, channel 9 | the master |
//! | Touching a fader | note 104 + fader (on/off) | stops its motor fighting the hand |
//! | SELECT under a fader | notes 24 to 31 | Go (lit: playing, blinks: Store armed) |
//! | SOLO | notes 8 to 15 | Flash (lit while held) |
//! | MUTE | notes 16 to 23 | Back (the fader to 0) |
//! | ◀◀ and ▶▶ (rewind, fast forward) | notes 91 and 92 | the song before / the next song |
//! | BANK ◀ and ▶ | notes 46 and 47 | the page of faders before / after |
//!
//! Motors: the console sends pitch bend back on the fader's channel. Key lights: a note
//! with velocity 127 (on), 1 (blinking) or 0 (off).

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lc_core::WingPort;
use lc_wing::colour;
use lc_wing::midi::{Command, Event, Modules, PAGE_DOWN, PAGE_UP};
use lc_wing::{StripKey, TOP};

use crate::lock;
use crate::midi::wing::{Opener, Pipe};

/// Faders on an X-Touch (and an X-Touch Compact): 8 and the main fader.
pub const FADERS: u8 = 9;
/// The main fader is strip 8, the last: the master.
const MAIN: u8 = 8;

// Mackie Control note numbers (the first of each row of 8).
const SOLO: u8 = 8;
const MUTE: u8 = 16;
const SELECT: u8 = 24;
const BANK_LEFT: u8 = 46;
const BANK_RIGHT: u8 = 47;
const REWIND: u8 = 91;
const FORWARD: u8 = 92;
const TOUCH: u8 = 104;

/// Which ALSA card is an X-Touch, from `/proc/asound/cards` (both models have "X-Touch"
/// in their USB name, in any case).
#[must_use]
pub fn card(cards: &str) -> Option<u32> {
    cards
        .lines()
        .filter(|line| {
            let line = line.to_lowercase();
            line.contains("x-touch") || line.contains("xtouch")
        })
        .find_map(|line| line.split_whitespace().next()?.parse().ok())
}

/// Reads Mackie Control, one byte at a time, into the wing's events.
#[derive(Debug, Default)]
pub struct Decoder {
    /// The status byte of the message being read (MIDI may leave out a repeated one).
    status: u8,
    /// Its first data byte, once read.
    first: Option<u8>,
}

impl Decoder {
    /// Feeds one byte; a whole message gives its event, if it means something to Zcenery.
    pub fn feed(&mut self, byte: u8) -> Option<Event> {
        if byte >= 0xF8 {
            // Clock and other real-time bytes can come in the middle of anything.
            return None;
        }
        if byte >= 0x80 {
            self.status = byte;
            self.first = None;
            return None;
        }
        let Some(first) = self.first.take() else {
            self.first = Some(byte);
            return None;
        };
        let channel = self.status & 0x0F;
        match self.status & 0xF0 {
            // A fader moved: pitch bend, low 7 bits first.
            0xE0 if channel < FADERS => Some(Event::Fader {
                strip: channel,
                value: (u16::from(byte) << 7 | u16::from(first)).min(TOP),
            }),
            // A key: note on with velocity 0 counts as let go, like note off.
            0x90 => key(first, byte > 0),
            0x80 => key(first, false),
            _ => None,
        }
    }
}

/// What a Mackie Control key does on the console.
fn key(note: u8, down: bool) -> Option<Event> {
    let strip_key = |key| {
        Some(Event::Key {
            strip: note % 8,
            key,
            down,
        })
    };
    match note {
        SOLO..=15 => strip_key(StripKey::Flash),
        MUTE..=23 => strip_key(StripKey::Back),
        SELECT..=31 => strip_key(StripKey::Go),
        // The master's keys: Go is the next song, Back the song before.
        FORWARD => Some(Event::Key {
            strip: MAIN,
            key: StripKey::Go,
            down,
        }),
        REWIND => Some(Event::Key {
            strip: MAIN,
            key: StripKey::Back,
            down,
        }),
        BANK_LEFT => Some(Event::Pad {
            key: PAGE_DOWN,
            down,
        }),
        BANK_RIGHT => Some(Event::Pad { key: PAGE_UP, down }),
        TOUCH..=112 => Some(Event::Touch {
            strip: note - TOUCH,
            on: down,
        }),
        _ => None,
    }
}

/// The Mackie Control bytes for one of the wing's commands (nothing if the X-Touch has no
/// such motor or light).
#[must_use]
pub fn encode(command: &Command) -> Vec<u8> {
    match *command {
        Command::Motor { strip, value } if strip < FADERS => {
            let value = value.min(TOP);
            let (low, high) = ((value & 0x7F) as u8, (value >> 7) as u8);
            vec![0xE0 | strip, low, high]
        }
        Command::Light { strip, key, colour } if strip < MAIN => {
            let row = match key {
                StripKey::Go => SELECT,
                StripKey::Flash => SOLO,
                StripKey::Back => MUTE,
            };
            // The X-Touch's keys are one colour: on for playing, flashing or a special,
            // blinking while Store waits for a Go, else off.
            let velocity = match colour {
                colour::PLAYING | colour::SPECIAL => 127,
                colour::STORE => 1,
                _ => 0,
            };
            vec![0x90, row + strip, velocity]
        }
        _ => Vec::new(),
    }
}

#[derive(Default)]
struct Shared {
    events: VecDeque<Event>,
    writer: Option<Box<dyn Write + Send>>,
}

/// An X-Touch as the engine's [`WingPort`]. A thread reads it; when it is unplugged it looks
/// again every two seconds.
#[derive(Clone, Default)]
pub struct XTouch {
    shared: Arc<Mutex<Shared>>,
}

impl XTouch {
    /// Looks for an X-Touch on USB and keeps looking while it is not there.
    #[must_use]
    pub fn start() -> Self {
        Self::with(Box::new(open_alsa), Duration::from_secs(2))
    }

    /// The X-Touch behind `open`, tried again `every` while it fails.
    #[must_use]
    pub fn with(mut open: Opener, every: Duration) -> Self {
        let xtouch = Self::default();
        let shared = Arc::clone(&xtouch.shared);
        std::thread::spawn(move || {
            loop {
                if let Ok((mut read, write)) = open() {
                    lock(&shared).writer = Some(write);
                    let mut decoder = Decoder::default();
                    let mut buf = [0u8; 256];
                    while let Ok(count) = read.read(&mut buf) {
                        if count == 0 {
                            break;
                        }
                        let mut shared = lock(&shared);
                        for byte in &buf[..count] {
                            if let Some(event) = decoder.feed(*byte) {
                                shared.events.push_back(event);
                            }
                        }
                    }
                    lock(&shared).writer = None;
                }
                // Nobody holds the X-Touch any more: the thread ends with the console.
                if Arc::strong_count(&shared) == 1 {
                    return;
                }
                std::thread::sleep(every);
            }
        });
        xtouch
    }
}

impl WingPort for XTouch {
    fn connected(&self) -> bool {
        lock(&self.shared).writer.is_some()
    }

    fn events(&mut self) -> Vec<Event> {
        lock(&self.shared).events.drain(..).collect()
    }

    fn send(&mut self, commands: &[Command]) {
        let bytes: Vec<u8> = commands.iter().flat_map(encode).collect();
        let mut shared = lock(&self.shared);
        if let Some(writer) = shared.writer.as_mut()
            && writer
                .write_all(&bytes)
                .and_then(|()| writer.flush())
                .is_err()
        {
            shared.writer = None;
        }
    }

    fn faders(&self) -> Option<u8> {
        self.connected().then_some(FADERS)
    }
}

fn open_alsa() -> io::Result<Pipe> {
    let cards = std::fs::read_to_string("/proc/asound/cards")?;
    let card = card(&cards).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no X-Touch"))?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(format!("/dev/snd/midiC{card}D0"))?;
    Ok((Box::new(file.try_clone()?), Box::new(file)))
}

/// The faders the console uses: the Zcenery wing when it is plugged in, else an X-Touch.
/// Both can stay plugged in; the wing wins.
#[derive(Clone)]
pub struct Faders {
    pub wing: crate::MidiWing,
    pub xtouch: XTouch,
    /// Whether the wing was the one in use last time (to clear the other's motors and
    /// lights when it changes).
    wing_last: bool,
}

impl Faders {
    #[must_use]
    pub const fn new(wing: crate::MidiWing, xtouch: XTouch) -> Self {
        Self {
            wing,
            xtouch,
            wing_last: false,
        }
    }
}

impl WingPort for Faders {
    fn connected(&self) -> bool {
        self.wing.connected() || self.xtouch.connected()
    }

    fn events(&mut self) -> Vec<Event> {
        let wing = self.wing.connected();
        let (mut used, ignored) = if wing {
            (self.wing.events(), self.xtouch.events())
        } else {
            (self.xtouch.events(), self.wing.events())
        };
        // The wing's "gone" (no modules) still counts after it is unplugged.
        used.extend(
            ignored
                .into_iter()
                .filter(|event| *event == Event::Modules(Modules::default())),
        );
        self.wing_last = wing;
        used
    }

    fn send(&mut self, commands: &[Command]) {
        if self.wing_last {
            self.wing.send(commands);
        } else {
            self.xtouch.send(commands);
        }
    }

    fn faders(&self) -> Option<u8> {
        if self.wing.connected() {
            None
        } else {
            self.xtouch.faders()
        }
    }
}

pub mod sim {
    //! An X-Touch in software, for the tests and for trying the console without one
    //! (`ZCENERY_SIM_XTOUCH=1`): its motors move its faders, which then say where they are,
    //! as a real one does.

    use std::io::{self, Read, Write};
    use std::sync::mpsc::{Receiver, Sender, channel};
    use std::sync::{Arc, Mutex};

    use super::{Opener, Pipe};
    use crate::lock;

    /// What the simulated X-Touch got from the console, for the tests.
    pub type Heard = Arc<Mutex<Vec<u8>>>;

    struct In(Receiver<Vec<u8>>, Vec<u8>);

    impl Read for In {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if self.1.is_empty() {
                // The console ends: the X-Touch is gone.
                self.1 = self.0.recv().unwrap_or_default();
            }
            let count = self.1.len().min(buf.len());
            buf[..count].copy_from_slice(&self.1[..count]);
            self.1.drain(..count);
            Ok(count)
        }
    }

    struct Out(Sender<Vec<u8>>, Heard);

    impl Write for Out {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            lock(&self.1).extend_from_slice(buf);
            // A motor moved its fader: the fader says where it is now.
            for message in buf.chunks(3) {
                if message.len() == 3 && message[0] & 0xF0 == 0xE0 {
                    self.0.send(message.to_vec()).ok();
                }
            }
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    /// A simulated X-Touch: the opener for [`super::XTouch::with`], a way to press its keys
    /// and move its faders (send Mackie Control bytes), and what it heard.
    #[must_use]
    pub fn xtouch() -> (Opener, Sender<Vec<u8>>, Heard) {
        let (hand, from_hand) = channel();
        let heard = Heard::default();
        let mut from_hand = Some(from_hand);
        let (to_console, heard_by) = (hand.clone(), Arc::clone(&heard));
        let opener: Opener = Box::new(move || -> io::Result<Pipe> {
            let input = from_hand
                .take()
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "unplugged"))?;
            Ok((
                Box::new(In(input, Vec::new())),
                Box::new(Out(to_console.clone(), Arc::clone(&heard_by))),
            ))
        });
        (opener, hand, heard)
    }
}

#[cfg(test)]
#[path = "../../tests/midi/xtouch.rs"]
mod tests;
