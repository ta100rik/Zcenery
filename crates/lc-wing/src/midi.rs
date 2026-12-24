//! The wing and the console over USB MIDI (D19). The programmer is a class-compliant USB
//! MIDI device, so Linux, macOS and Windows need no driver.
//!
//! | What | Way | MIDI |
//! |---|---|---|
//! | A fader moved / where a motor goes | both | CC `strip` (high 7 bits) then CC `strip + 32` (low 7 bits), channel 1 |
//! | A fader touched | wing → console | note `strip` on/off, channel 2 |
//! | Go, Flash, Back | wing → console | note `strip × 3 + key` on/off, channel 1 |
//! | Lights in those keys | console → wing | note `strip × 3 + key`, velocity = colour, channel 1 |
//! | Programmer pad keys | both | note `key` on/off (lights: velocity), channel 3 |
//! | Encoders | wing → console | CC `encoder`, 64 ± steps, channel 3 |
//! | The modules, in bus order | wing → console | SysEx `F0 7D 5A 01 version count (kind id×5)… F7` |
//! | Ask for the modules | console → wing | SysEx `F0 7D 5A 02 F7` |
//!
//! `7D` is MIDI's manufacturer id for non-commercial use; `5A` is "Z".

use crate::bus::{Read, Writer};
use crate::update::{Reply, STEP_MAX, Step, pack7, unpack7};
use crate::{MODULES, StripKey, TOP};

/// Strips (faders) one wing can have: 6 modules of 4, and room to grow to 32.
pub const STRIPS: u8 = 32;
/// Keys on the programmer: the 24-key pad, page up and down, 6 encoder pushes.
pub const PAD_KEYS: u8 = 32;
/// The programmer's page keys, after the 24 pad keys: the page of scene faders before and
/// after (an X-Touch's Bank keys send these too, D238).
pub const PAGE_DOWN: u8 = 24;
pub const PAGE_UP: u8 = 25;
/// Encoders on the programmer.
pub const ENCODERS: u8 = 6;
const STRIP_CH: u8 = 0;
const TOUCH_CH: u8 = 1;
const PAD_CH: u8 = 2;
const SYSEX: [u8; 3] = [0xF0, 0x7D, 0x5A];
/// Longest SysEx: the modules list or a firmware step.
const SYSEX_MAX: usize = 64;

/// What a module is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// 4 motor faders and 12 keys.
    Faders,
    /// 12 extra keys.
    Keys,
}

/// One module on the bus: its kind and a short id from the Pico's serial number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Module {
    pub kind: Kind,
    /// 35 bits of the Pico's serial number, so the console can tell modules apart.
    pub id: u64,
}

/// The modules in bus order (the order they answered, not where they sit).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Modules {
    pub version: u8,
    pub count: u8,
    pub list: [Option<Module>; MODULES],
}

impl Modules {
    pub fn iter(&self) -> impl Iterator<Item = Module> + '_ {
        self.list
            .iter()
            .take(usize::from(self.count))
            .flatten()
            .copied()
    }
}

/// From the wing to the console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// A fader is at `value` (0..=[`TOP`]).
    Fader { strip: u8, value: u16 },
    /// A fader is touched or let go.
    Touch { strip: u8, on: bool },
    /// Go, Flash or Back under a fader.
    Key {
        strip: u8,
        key: StripKey,
        down: bool,
    },
    /// A key on the programmer.
    Pad { key: u8, down: bool },
    /// An encoder turned `steps` (+ clockwise).
    Encoder { encoder: u8, steps: i8 },
    /// The modules on the bus.
    Modules(Modules),
    /// The answer to a firmware update step (D193).
    Update(Reply),
}

/// From the console to the wing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    /// Move a fader's motor to `value`.
    Motor { strip: u8, value: u16 },
    /// Light a key under a fader: 0 off, 1–127 a colour (see the firmware's palette).
    Light {
        strip: u8,
        key: StripKey,
        colour: u8,
    },
    /// Light a key on the programmer.
    PadLight { key: u8, colour: u8 },
    /// Ask which modules are there.
    AskModules,
    /// A step of new firmware (D193).
    Update(Step),
}

/// Writes up to 3 bytes of a channel message; returns how many.
fn channel(out: &mut [u8], status: u8, ch: u8, a: u8, b: u8) -> usize {
    out[0] = status | ch;
    out[1] = a & 0x7F;
    out[2] = b & 0x7F;
    3
}

fn fourteen(out: &mut [u8], strip: u8, value: u16) -> usize {
    let value = value.min(TOP);
    let (high, low) = ((value >> 7) as u8, (value & 0x7F) as u8);
    channel(out, 0xB0, STRIP_CH, strip, high);
    channel(&mut out[3..], 0xB0, STRIP_CH, strip + 32, low);
    6
}

fn note(out: &mut [u8], ch: u8, note: u8, on: bool, velocity: u8) -> usize {
    if on {
        channel(out, 0x90, ch, note, velocity.max(1))
    } else {
        channel(out, 0x80, ch, note, 0)
    }
}

impl Event {
    /// The MIDI bytes; `out` needs room for [`SYSEX_MAX`] bytes. Returns how many.
    pub fn write(&self, out: &mut [u8; 64]) -> usize {
        match *self {
            Self::Fader { strip, value } => fourteen(out, strip, value),
            Self::Touch { strip, on } => note(out, TOUCH_CH, strip, on, 127),
            Self::Key { strip, key, down } => {
                note(out, STRIP_CH, strip * 3 + key.index(), down, 127)
            }
            Self::Pad { key, down } => note(out, PAD_CH, key, down, 127),
            Self::Encoder { encoder, steps } => {
                let value = (64 + i16::from(steps.clamp(-63, 63))) as u8;
                channel(out, 0xB0, PAD_CH, encoder, value)
            }
            Self::Modules(modules) => {
                out[..3].copy_from_slice(&SYSEX);
                out[3] = 1;
                out[4] = modules.version & 0x7F;
                out[5] = modules.count.min(MODULES as u8);
                let mut at = 6;
                for module in modules.iter() {
                    out[at] = match module.kind {
                        Kind::Faders => 1,
                        Kind::Keys => 2,
                    };
                    for bit in 0..5 {
                        let part = ((module.id >> (7 * (4 - bit))) & 0x7F) as u8;
                        out[at + 1 + bit] = part;
                    }
                    at += 6;
                }
                out[at] = 0xF7;
                at + 1
            }
            Self::Update(reply) => {
                let mut body = [0u8; 8];
                let mut w = Writer {
                    out: &mut body,
                    at: 0,
                };
                reply.body(&mut w);
                let n = w.at;
                sysex(out, 4, &body[..n])
            }
        }
    }
}

/// `F0 7D 5A kind (8-bit body as 7-bit data) F7`; returns its length.
fn sysex(out: &mut [u8; 64], kind: u8, body: &[u8]) -> usize {
    out[..3].copy_from_slice(&SYSEX);
    out[3] = kind;
    let n = pack7(body, &mut out[4..63]);
    out[4 + n] = 0xF7;
    5 + n
}

/// The 8-bit body of one of our SysEx messages.
fn sysex_body(body: &[u8], out: &mut [u8; STEP_MAX + 8]) -> usize {
    let data = &body[4..body.len() - 1];
    unpack7(data, out)
}

impl Command {
    /// The MIDI bytes; returns how many.
    pub fn write(&self, out: &mut [u8; 64]) -> usize {
        match *self {
            Self::Motor { strip, value } => fourteen(out, strip, value),
            Self::Light { strip, key, colour } => {
                note(out, STRIP_CH, strip * 3 + key.index(), colour > 0, colour)
            }
            Self::PadLight { key, colour } => note(out, PAD_CH, key, colour > 0, colour),
            Self::AskModules => {
                out[..3].copy_from_slice(&SYSEX);
                out[3] = 2;
                out[4] = 0xF7;
                5
            }
            Self::Update(step) => {
                let mut body = [0u8; STEP_MAX + 8];
                let mut w = Writer {
                    out: &mut body,
                    at: 0,
                };
                step.body(&mut w);
                let n = w.at;
                sysex(out, 3, &body[..n])
            }
        }
    }
}

/// One MIDI message as it came in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Raw {
    On { ch: u8, note: u8, velocity: u8 },
    Off { ch: u8, note: u8 },
    Cc { ch: u8, cc: u8, value: u8 },
    Sysex,
}

/// Reads MIDI bytes one at a time (running status, SysEx, real-time bytes in between) and
/// gives whole messages. Both sides use it: the console for [`Event`]s, the wing for
/// [`Command`]s.
pub struct Reader {
    status: u8,
    data: [u8; 2],
    have: usize,
    sysex: [u8; SYSEX_MAX],
    sysex_len: usize,
    in_sysex: bool,
    /// The high 7 bits of every strip's 14-bit value, waiting for the low 7.
    high: [Option<u8>; STRIPS as usize],
}

impl Default for Reader {
    fn default() -> Self {
        Self::new()
    }
}

impl Reader {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            status: 0,
            data: [0; 2],
            have: 0,
            sysex: [0; SYSEX_MAX],
            sysex_len: 0,
            in_sysex: false,
            high: [None; STRIPS as usize],
        }
    }

    fn raw(&mut self, byte: u8) -> Option<Raw> {
        match byte {
            // Real-time bytes may come anywhere and change nothing here.
            0xF8..=0xFF => None,
            0xF0 => {
                self.in_sysex = true;
                self.sysex_len = 0;
                self.push_sysex(byte);
                None
            }
            0xF7 => {
                let was = self.in_sysex;
                self.in_sysex = false;
                if was {
                    self.push_sysex(byte);
                    Some(Raw::Sysex)
                } else {
                    None
                }
            }
            0x80..=0xEF => {
                self.status = byte;
                self.have = 0;
                self.in_sysex = false;
                None
            }
            0xF1..=0xF6 => {
                self.status = 0;
                self.in_sysex = false;
                None
            }
            _ if self.in_sysex => {
                self.push_sysex(byte);
                None
            }
            _ if self.status == 0 => None,
            _ => {
                self.data[self.have] = byte;
                self.have += 1;
                let needs = if matches!(self.status & 0xF0, 0xC0 | 0xD0) {
                    1
                } else {
                    2
                };
                if self.have < needs {
                    return None;
                }
                self.have = 0;
                let ch = self.status & 0x0F;
                let [a, b] = self.data;
                match self.status & 0xF0 {
                    0x90 if b > 0 => Some(Raw::On {
                        ch,
                        note: a,
                        velocity: b,
                    }),
                    0x90 | 0x80 => Some(Raw::Off { ch, note: a }),
                    0xB0 => Some(Raw::Cc {
                        ch,
                        cc: a,
                        value: b,
                    }),
                    _ => None,
                }
            }
        }
    }

    fn push_sysex(&mut self, byte: u8) {
        if self.sysex_len < SYSEX_MAX {
            self.sysex[self.sysex_len] = byte;
            self.sysex_len += 1;
        } else {
            // Too long for us: not ours.
            self.in_sysex = false;
        }
    }

    /// A strip's 14-bit value, whole once its low 7 bits came.
    fn fourteen(&mut self, cc: u8, value: u8) -> Option<(u8, u16)> {
        match cc {
            0..32 => {
                self.high[usize::from(cc)] = Some(value);
                None
            }
            32..64 => {
                let strip = cc - 32;
                let high = self.high[usize::from(strip)].take()?;
                Some((strip, (u16::from(high) << 7) | u16::from(value)))
            }
            _ => None,
        }
    }

    fn ours(&self) -> Option<&[u8]> {
        let body = &self.sysex[..self.sysex_len];
        (body.len() >= 5 && body[..3] == SYSEX).then_some(body)
    }

    /// Feeds one byte from the wing; gives an event when one is whole.
    pub fn event(&mut self, byte: u8) -> Option<Event> {
        match self.raw(byte)? {
            Raw::Cc {
                ch: STRIP_CH,
                cc,
                value,
            } => {
                let (strip, value) = self.fourteen(cc, value)?;
                Some(Event::Fader { strip, value })
            }
            Raw::Cc {
                ch: PAD_CH,
                cc,
                value,
            } if cc < ENCODERS => {
                let steps = value as i8 - 64;
                Some(Event::Encoder { encoder: cc, steps })
            }
            Raw::On { ch, note, .. } => key(ch, note, true),
            Raw::Off { ch, note } => key(ch, note, false),
            Raw::Sysex => {
                let body = self.ours()?;
                match body[3] {
                    1 => modules(body).map(Event::Modules),
                    4 => {
                        let mut bytes = [0u8; STEP_MAX + 8];
                        let n = sysex_body(body, &mut bytes);
                        let mut r = Read {
                            bytes: &bytes[..n],
                            at: 0,
                        };
                        Reply::parse(&mut r).map(Event::Update)
                    }
                    _ => None,
                }
            }
            Raw::Cc { .. } => None,
        }
    }

    /// Feeds one byte from the console; gives a command when one is whole.
    pub fn command(&mut self, byte: u8) -> Option<Command> {
        match self.raw(byte)? {
            Raw::Cc {
                ch: STRIP_CH,
                cc,
                value,
            } => {
                let (strip, value) = self.fourteen(cc, value)?;
                Some(Command::Motor { strip, value })
            }
            Raw::On {
                ch: STRIP_CH,
                note,
                velocity,
            } => light(note, velocity),
            Raw::Off { ch: STRIP_CH, note } => light(note, 0),
            Raw::On {
                ch: PAD_CH,
                note,
                velocity,
            } => Some(Command::PadLight {
                key: note,
                colour: velocity,
            }),
            Raw::Off { ch: PAD_CH, note } => Some(Command::PadLight {
                key: note,
                colour: 0,
            }),
            Raw::Sysex => {
                let body = self.ours()?;
                match body[3] {
                    2 => Some(Command::AskModules),
                    3 => {
                        let mut bytes = [0u8; STEP_MAX + 8];
                        let n = sysex_body(body, &mut bytes);
                        let mut r = Read {
                            bytes: &bytes[..n],
                            at: 0,
                        };
                        Step::parse(&mut r).map(Command::Update)
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

fn key(ch: u8, note: u8, down: bool) -> Option<Event> {
    match ch {
        STRIP_CH => Some(Event::Key {
            strip: note / 3,
            key: StripKey::from_index(note % 3)?,
            down,
        }),
        TOUCH_CH if note < STRIPS => Some(Event::Touch {
            strip: note,
            on: down,
        }),
        PAD_CH if note < PAD_KEYS => Some(Event::Pad { key: note, down }),
        _ => None,
    }
}

fn light(note: u8, colour: u8) -> Option<Command> {
    Some(Command::Light {
        strip: note / 3,
        key: StripKey::from_index(note % 3)?,
        colour,
    })
}

fn modules(body: &[u8]) -> Option<Modules> {
    let count = usize::from(*body.get(5)?).min(MODULES);
    let mut out = Modules {
        version: *body.get(4)?,
        count: count as u8,
        list: [None; MODULES],
    };
    for (slot, place) in out.list.iter_mut().enumerate().take(count) {
        let at = 6 + slot * 6;
        let part = body.get(at..at + 6)?;
        let kind = match part[0] {
            1 => Kind::Faders,
            2 => Kind::Keys,
            _ => return None,
        };
        let id = part[1..]
            .iter()
            .fold(0u64, |id, byte| (id << 7) | u64::from(byte & 0x7F));
        *place = Some(Module { kind, id });
    }
    Some(out)
}

#[cfg(test)]
#[path = "../tests/midi.rs"]
mod tests;
