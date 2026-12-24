//! New firmware for the wing from the console (D193). The console sends the firmware in
//! small [`Step`]s and waits for the [`Reply`] to each; the programmer installs its own
//! firmware or passes the steps over the bus to one fader module.
//!
//! The board writes the new firmware next to the running one (the bootloader's update
//! area) and only switches after the whole image arrived with the right CRC-32. The
//! bootloader then starts it on trial; if it doesn't confirm itself (crash, hang, or it
//! can't reach the programmer or console), the next start goes back to the old firmware.

use crate::bus::Writer;

/// Firmware bytes in one [`Step::Chunk`]: fits a bus frame and a short SysEx.
pub const CHUNK: usize = 28;
/// Flash is written a sector at a time.
pub const SECTOR: usize = 4096;
/// Largest firmware the update area holds.
pub const MAX_IMAGE: u32 = 512 * 1024;

/// Which board gets new firmware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// The programmer, on the console's USB cable.
    Programmer,
    /// The fader module with this id (as in [`crate::midi::Module::id`]).
    Module(u64),
}

/// One step of an update, from the console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// A new image of `size` bytes with CRC-32 `crc` is coming for `target`.
    Begin { target: Target, size: u32, crc: u32 },
    /// `len` bytes of the image at `offset`.
    Chunk {
        offset: u32,
        len: u8,
        data: [u8; CHUNK],
    },
    /// All sent: check it and switch to it.
    End,
    /// Stop; the running firmware stays.
    Abort,
}

/// Why an update stopped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fail {
    /// The image doesn't fit.
    TooBig,
    /// A step that doesn't follow (a chunk before Begin, a gap).
    Order,
    /// Writing the flash failed.
    Flash,
    /// The image arrived damaged.
    Crc,
    /// No module with that id on the bus.
    NoModule,
    /// The module didn't answer.
    NoAnswer,
}

/// The wing's answer to a step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    /// Ready for the bytes from `next` on.
    Ready {
        next: u32,
    },
    /// Installed: the board restarts into it now.
    Done,
    Failed(Fail),
}

/// CRC-32 (IEEE), continued from `crc` (start with 0).
#[must_use]
pub fn crc32(crc: u32, bytes: &[u8]) -> u32 {
    let mut crc = !crc;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 0 {
                crc >> 1
            } else {
                (crc >> 1) ^ 0xEDB8_8320
            };
        }
    }
    !crc
}

/// Writing the flash went wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlashError;

/// Where a board keeps the new firmware: its bootloader's update area.
pub trait Sink {
    /// Makes room for an image of `size` bytes (erases the update area).
    fn prepare(&mut self, size: u32) -> Result<(), FlashError>;
    /// Writes a whole sector (or the last part of one) at `offset`.
    fn write(&mut self, offset: u32, data: &[u8]) -> Result<(), FlashError>;
    /// Marks the image to be started on trial at the next start.
    fn install(&mut self) -> Result<(), FlashError>;
}

/// Takes the steps on a board and writes the image a sector at a time.
pub struct Receiver {
    size: u32,
    want: u32,
    crc: u32,
    next: u32,
    sector: [u8; SECTOR],
    fill: usize,
    active: bool,
}

impl Default for Receiver {
    fn default() -> Self {
        Self::new()
    }
}

impl Receiver {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            size: 0,
            want: 0,
            crc: 0,
            next: 0,
            sector: [0xFF; SECTOR],
            fill: 0,
            active: false,
        }
    }

    /// True between Begin and End or Abort.
    #[must_use]
    pub const fn active(&self) -> bool {
        self.active
    }

    fn flush(&mut self, sink: &mut impl Sink) -> Result<(), Fail> {
        if self.fill == 0 {
            return Ok(());
        }
        let offset = self.next - self.fill as u32;
        sink.write(offset, &self.sector[..self.fill])
            .map_err(|FlashError| Fail::Flash)?;
        self.fill = 0;
        self.sector = [0xFF; SECTOR];
        Ok(())
    }

    /// One step; gives the answer for the console.
    pub fn step(&mut self, sink: &mut impl Sink, step: &Step) -> Reply {
        match self.take(sink, step) {
            Ok(reply) => reply,
            Err(fail) => {
                self.active = false;
                Reply::Failed(fail)
            }
        }
    }

    fn take(&mut self, sink: &mut impl Sink, step: &Step) -> Result<Reply, Fail> {
        match *step {
            Step::Begin { size, crc, .. } => {
                self.active = false;
                if size == 0 || size > MAX_IMAGE {
                    return Err(Fail::TooBig);
                }
                sink.prepare(size).map_err(|FlashError| Fail::Flash)?;
                *self = Self {
                    size,
                    want: crc,
                    active: true,
                    ..Self::new()
                };
                Ok(Reply::Ready { next: 0 })
            }
            Step::Chunk { offset, len, data } => {
                if !self.active {
                    return Err(Fail::Order);
                }
                let len = usize::from(len).min(CHUNK);
                let end = offset + len as u32;
                // Sent again (our answer got lost): we already have it.
                if end <= self.next {
                    return Ok(Reply::Ready { next: self.next });
                }
                if offset != self.next || end > self.size {
                    return Err(Fail::Order);
                }
                for byte in &data[..len] {
                    self.sector[self.fill] = *byte;
                    self.fill += 1;
                    self.next += 1;
                    if self.fill == SECTOR {
                        self.flush(sink)?;
                    }
                }
                self.crc = crc32(self.crc, &data[..len]);
                Ok(Reply::Ready { next: self.next })
            }
            Step::End => {
                if !self.active || self.next != self.size {
                    return Err(Fail::Order);
                }
                if self.crc != self.want {
                    return Err(Fail::Crc);
                }
                self.flush(sink)?;
                sink.install().map_err(|FlashError| Fail::Flash)?;
                self.active = false;
                Ok(Reply::Done)
            }
            Step::Abort => {
                self.active = false;
                Ok(Reply::Ready { next: 0 })
            }
        }
    }
}

// ---- bytes: the same body on the bus and (7-bit packed) in SysEx ----

/// Longest step body: kind, offset, length, a chunk.
pub const STEP_MAX: usize = 1 + 4 + 1 + CHUNK;

impl Step {
    pub(crate) fn body(&self, w: &mut Writer<'_>) {
        match *self {
            Self::Begin { target, size, crc } => {
                w.byte(0);
                match target {
                    Target::Programmer => {
                        w.byte(0);
                        w.u64(0);
                    }
                    Target::Module(id) => {
                        w.byte(1);
                        w.u64(id);
                    }
                }
                w.u32(size);
                w.u32(crc);
            }
            Self::Chunk { offset, len, data } => {
                w.byte(1);
                w.u32(offset);
                w.byte(len);
                for byte in &data[..usize::from(len).min(CHUNK)] {
                    w.byte(*byte);
                }
            }
            Self::End => w.byte(2),
            Self::Abort => w.byte(3),
        }
    }

    pub(crate) fn parse(r: &mut crate::bus::Read<'_>) -> Option<Self> {
        Some(match r.byte()? {
            0 => {
                let module = r.byte()?;
                let id = r.u64()?;
                Self::Begin {
                    target: if module == 1 {
                        Target::Module(id)
                    } else {
                        Target::Programmer
                    },
                    size: r.u32()?,
                    crc: r.u32()?,
                }
            }
            1 => {
                let offset = r.u32()?;
                let len = r.byte()?.min(CHUNK as u8);
                let mut data = [0u8; CHUNK];
                for byte in &mut data[..usize::from(len)] {
                    *byte = r.byte()?;
                }
                Self::Chunk { offset, len, data }
            }
            2 => Self::End,
            3 => Self::Abort,
            _ => return None,
        })
    }
}

impl Reply {
    pub(crate) fn body(&self, w: &mut Writer<'_>) {
        match *self {
            Self::Ready { next } => {
                w.byte(0);
                w.u32(next);
            }
            Self::Done => w.byte(1),
            Self::Failed(fail) => {
                w.byte(2);
                w.byte(match fail {
                    Fail::TooBig => 0,
                    Fail::Order => 1,
                    Fail::Flash => 2,
                    Fail::Crc => 3,
                    Fail::NoModule => 4,
                    Fail::NoAnswer => 5,
                });
            }
        }
    }

    pub(crate) fn parse(r: &mut crate::bus::Read<'_>) -> Option<Self> {
        Some(match r.byte()? {
            0 => Self::Ready { next: r.u32()? },
            1 => Self::Done,
            2 => Self::Failed(match r.byte()? {
                0 => Fail::TooBig,
                1 => Fail::Order,
                2 => Fail::Flash,
                3 => Fail::Crc,
                4 => Fail::NoModule,
                _ => Fail::NoAnswer,
            }),
            _ => return None,
        })
    }
}

/// 8-bit bytes as 7-bit SysEx data: every 7 bytes become 8 (the high bits first).
pub fn pack7(bytes: &[u8], out: &mut [u8]) -> usize {
    let mut at = 0;
    for group in bytes.chunks(7) {
        let mut high = 0u8;
        for (index, byte) in group.iter().enumerate() {
            high |= (byte >> 7) << index;
        }
        out[at] = high;
        at += 1;
        for byte in group {
            out[at] = byte & 0x7F;
            at += 1;
        }
    }
    at
}

/// The other way; returns how many bytes.
pub fn unpack7(data: &[u8], out: &mut [u8]) -> usize {
    let mut at = 0;
    for group in data.chunks(8) {
        let Some((&high, rest)) = group.split_first() else {
            break;
        };
        for (index, byte) in rest.iter().enumerate() {
            if at < out.len() {
                out[at] = byte | (((high >> index) & 1) << 7);
                at += 1;
            }
        }
    }
    at
}

#[cfg(test)]
#[path = "../tests/update.rs"]
mod tests;
