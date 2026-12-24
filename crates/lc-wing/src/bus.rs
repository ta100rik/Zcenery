//! The bus inside the wing (D42): RS485 in the link cable, the programmer asks and one
//! module answers at a time. A frame is a message, a CRC-8 and COBS, ended by a 0 byte, so a
//! module that starts listening halfway finds the next frame by itself.
//!
//! New modules have no address. The programmer sends [`Msg::Find`]; every module without an
//! address answers [`Msg::Here`] with its Pico serial number in a slot picked from that
//! number, so two modules rarely answer at once (and are found next round when they do).
//! [`Msg::Address`] then gives it a short address, and [`Msg::Ask`] / [`Msg::State`] go
//! round every module about 500 times a second.

use crate::update::{Reply, Step};
use crate::{FADERS, KEYS};

/// Longest frame on the wire, with COBS and the 0 at the end.
pub const FRAME: usize = 48;
/// Answer slots after [`Msg::Find`].
pub const SLOTS: u8 = 16;
/// The address every module listens to.
pub const ALL: u8 = 0xFF;
/// The bus speed: 1 Mbit/s, well inside what the MAX3485 boards do over 15 cm link cables.
pub const BAUD: u32 = 1_000_000;
/// How long one answer slot after [`Msg::Find`] lasts: a [`Msg::Here`] frame and some room.
pub const SLOT_US: u64 = 400;
/// How long the programmer waits for a [`Msg::State`] after an [`Msg::Ask`].
pub const ANSWER_US: u64 = 800;
/// A motor target that means "let go of the fader".
pub const FREE: u16 = u16::MAX;

/// What a module is, on the bus.
pub const KIND_FADERS: u8 = 1;
pub const KIND_KEYS: u8 = 2;

/// One message on the bus.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Programmer → modules without an address: say who you are, in your slot of `round`.
    Find { round: u8 },
    /// Module → programmer: here I am.
    Here { serial: u64, kind: u8 },
    /// Programmer → the module with `serial`: from now on you are `address`.
    Address { serial: u64, address: u8 },
    /// Programmer → one module: where its motors go and how its keys light; answer now.
    Ask {
        address: u8,
        motors: [u16; FADERS],
        lights: [u8; KEYS],
    },
    /// Module → programmer: its faders, which are touched, which keys are down.
    State {
        address: u8,
        faders: [u16; FADERS],
        touched: u8,
        keys: u16,
    },
    /// Programmer → one module: a step of new firmware (D193).
    Update { address: u8, step: Step },
    /// Module → programmer: its answer to that step.
    Updated { address: u8, reply: Reply },
}

/// The slot a module answers [`Msg::Find`] in.
#[must_use]
pub fn slot(serial: u64, round: u8) -> u8 {
    // A cheap mix so neighbouring serial numbers land apart, and differently each round.
    let mixed = (serial ^ u64::from(round).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_mul(0xBF58_476D_1CE4_E5B9);

    (mixed >> 59) as u8 % SLOTS
}

/// CRC-8 (polynomial 0x07) of `bytes`.
#[must_use]
pub fn crc8(bytes: &[u8]) -> u8 {
    bytes.iter().fold(0u8, |crc, byte| {
        (0..8).fold(crc ^ byte, |crc, _| {
            if crc & 0x80 == 0 {
                crc << 1
            } else {
                (crc << 1) ^ 0x07
            }
        })
    })
}

pub(crate) struct Writer<'a> {
    pub(crate) out: &'a mut [u8],
    pub(crate) at: usize,
}

impl Writer<'_> {
    pub(crate) fn byte(&mut self, byte: u8) {
        self.out[self.at] = byte;
        self.at += 1;
    }
    pub(crate) fn u32(&mut self, value: u32) {
        for byte in value.to_le_bytes() {
            self.byte(byte);
        }
    }
    pub(crate) fn u16(&mut self, value: u16) {
        for byte in value.to_le_bytes() {
            self.byte(byte);
        }
    }
    pub(crate) fn u64(&mut self, value: u64) {
        for byte in value.to_le_bytes() {
            self.byte(byte);
        }
    }
}

pub(crate) struct Read<'a> {
    pub(crate) bytes: &'a [u8],
    pub(crate) at: usize,
}

impl Read<'_> {
    pub(crate) fn byte(&mut self) -> Option<u8> {
        let byte = *self.bytes.get(self.at)?;
        self.at += 1;
        Some(byte)
    }
    pub(crate) fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes([
            self.byte()?,
            self.byte()?,
            self.byte()?,
            self.byte()?,
        ]))
    }
    pub(crate) fn u16(&mut self) -> Option<u16> {
        Some(u16::from_le_bytes([self.byte()?, self.byte()?]))
    }
    pub(crate) fn u64(&mut self) -> Option<u64> {
        let mut bytes = [0; 8];
        for byte in &mut bytes {
            *byte = self.byte()?;
        }
        Some(u64::from_le_bytes(bytes))
    }
}

impl Msg {
    /// The message's bytes without CRC or COBS.
    fn body(&self, out: &mut [u8]) -> usize {
        let mut w = Writer { out, at: 0 };
        match *self {
            Self::Find { round } => {
                w.byte(1);
                w.byte(round);
            }
            Self::Here { serial, kind } => {
                w.byte(2);
                w.u64(serial);
                w.byte(kind);
            }
            Self::Address { serial, address } => {
                w.byte(3);
                w.u64(serial);
                w.byte(address);
            }
            Self::Ask {
                address,
                motors,
                lights,
            } => {
                w.byte(4);
                w.byte(address);
                motors.iter().for_each(|motor| w.u16(*motor));
                lights.iter().for_each(|light| w.byte(*light));
            }
            Self::State {
                address,
                faders,
                touched,
                keys,
            } => {
                w.byte(5);
                w.byte(address);
                faders.iter().for_each(|fader| w.u16(*fader));
                w.byte(touched);
                w.u16(keys);
            }
            Self::Update { address, step } => {
                w.byte(6);
                w.byte(address);
                step.body(&mut w);
            }
            Self::Updated { address, reply } => {
                w.byte(7);
                w.byte(address);
                reply.body(&mut w);
            }
        }
        w.at
    }

    fn parse(bytes: &[u8]) -> Option<Self> {
        let mut r = Read { bytes, at: 0 };
        let msg = match r.byte()? {
            1 => Self::Find { round: r.byte()? },
            2 => Self::Here {
                serial: r.u64()?,
                kind: r.byte()?,
            },
            3 => Self::Address {
                serial: r.u64()?,
                address: r.byte()?,
            },
            4 => {
                let address = r.byte()?;
                let mut motors = [0; FADERS];
                for motor in &mut motors {
                    *motor = r.u16()?;
                }
                let mut lights = [0; KEYS];
                for light in &mut lights {
                    *light = r.byte()?;
                }
                Self::Ask {
                    address,
                    motors,
                    lights,
                }
            }
            5 => {
                let address = r.byte()?;
                let mut faders = [0; FADERS];
                for fader in &mut faders {
                    *fader = r.u16()?;
                }
                Self::State {
                    address,
                    faders,
                    touched: r.byte()?,
                    keys: r.u16()?,
                }
            }
            6 => Self::Update {
                address: r.byte()?,
                step: Step::parse(&mut r)?,
            },
            7 => Self::Updated {
                address: r.byte()?,
                reply: Reply::parse(&mut r)?,
            },
            _ => return None,
        };
        (r.at == bytes.len()).then_some(msg)
    }

    /// The frame for the wire: COBS of the message and its CRC, then a 0. Returns its length.
    pub fn frame(&self, out: &mut [u8; FRAME]) -> usize {
        let mut body = [0u8; FRAME];
        let n = self.body(&mut body);
        body[n] = crc8(&body[..n]);
        cobs(&body[..=n], out)
    }
}

/// COBS: no 0 inside, a 0 at the end.
fn cobs(input: &[u8], out: &mut [u8; FRAME]) -> usize {
    let mut code_at = 0;
    let mut at = 1;
    let mut code = 1u8;
    for &byte in input {
        if byte == 0 {
            out[code_at] = code;
            code_at = at;
            at += 1;
            code = 1;
        } else {
            out[at] = byte;
            at += 1;
            code += 1;
            if code == 0xFF {
                out[code_at] = code;
                code_at = at;
                at += 1;
                code = 1;
            }
        }
    }
    out[code_at] = code;
    out[at] = 0;
    at + 1
}

/// Reads frames from the bus a byte at a time.
pub struct Deframer {
    buf: [u8; FRAME],
    len: usize,
    lost: bool,
}

impl Default for Deframer {
    fn default() -> Self {
        Self::new()
    }
}

impl Deframer {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [0; FRAME],
            len: 0,
            lost: false,
        }
    }

    /// Feeds one byte; gives a message when a whole, correct frame ended. A damaged frame
    /// is dropped: the programmer simply asks again.
    pub fn push(&mut self, byte: u8) -> Option<Msg> {
        if byte != 0 {
            if self.len < FRAME {
                self.buf[self.len] = byte;
                self.len += 1;
            } else {
                self.lost = true;
            }
            return None;
        }
        let (len, lost) = (self.len, self.lost);
        self.len = 0;
        self.lost = false;
        if lost || len == 0 {
            return None;
        }
        let mut body = [0u8; FRAME];
        let n = uncobs(&self.buf[..len], &mut body)?;
        let (message, crc) = body[..n].split_at(n.checked_sub(1)?);
        (crc8(message) == crc[0])
            .then(|| Msg::parse(message))
            .flatten()
    }
}

fn uncobs(input: &[u8], out: &mut [u8; FRAME]) -> Option<usize> {
    let (mut at, mut n) = (0, 0);
    while at < input.len() {
        let code = usize::from(input[at]);
        if code == 0 {
            return None;
        }
        at += 1;
        for _ in 1..code {
            *out.get_mut(n)? = *input.get(at)?;
            n += 1;
            at += 1;
        }
        if code < 0xFF && at < input.len() {
            *out.get_mut(n)? = 0;
            n += 1;
        }
    }
    Some(n)
}

#[cfg(test)]
#[path = "../tests/bus.rs"]
mod tests;
