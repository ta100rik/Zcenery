//! The fader wing's messages (M9, D24), shared by the Pico firmware and the console.
//!
//! The wing is a programmer module (24-key pad, 6 encoders, page keys, USB hub, its own
//! Pico) and 1–6 fader modules of 4 motor faders, each with its own Pico, joined by a link
//! cable with an RS485 bus (D42). Two links:
//!
//! - [`bus`]: inside the wing, the programmer asks every module in turn (RS485, COBS frames
//!   with a CRC). Modules find each other by the Pico's serial number; the console learns
//!   which one sits where by a key press on each, left to right (the owner chose this).
//! - [`midi`]: the programmer to the console over USB MIDI (D19), so no driver is needed and
//!   the wing also works as a plain MIDI controller.
//!
//! [`motor`] moves a fader to where the console wants it and lets go when it is touched;
//! [`keys`] debounces the keys. `no_std`, no allocation: everything fits in a Pico.

#![no_std]

pub mod bus;
pub mod midi;
pub mod modules;
pub mod update;
pub mod usb;

/// Faders on one fader module.
pub const FADERS: usize = 4;
/// Keys on one fader module: Go, Flash and Back under each fader.
pub const KEYS: usize = 12;
/// Fader modules on one wing at most (the configurator offers 1 to 6).
pub const MODULES: usize = 6;
/// A fader's position or target: 0 at the bottom to [`TOP`] at the top (14 bits, as MIDI).
pub const TOP: u16 = 16383;
/// The firmware's message version: the console and the wing must agree on it.
pub const VERSION: u8 = 1;

/// Key light colours: the console sends the number, the firmware shows it.
pub mod colour {
    pub const OFF: u8 = 0;
    /// Something is there.
    pub const DIM: u8 = 1;
    /// Plays now.
    pub const PLAYING: u8 = 2;
    /// Store is armed: Go stores here.
    pub const STORE: u8 = 3;
    /// A special.
    pub const SPECIAL: u8 = 4;

    /// The LED colour (red, green, blue) for a colour number; unknown numbers are off.
    #[must_use]
    pub const fn rgb(colour: u8) -> [u8; 3] {
        match colour {
            DIM => [24, 24, 24],
            PLAYING => [0, 160, 40],
            STORE => [200, 0, 0],
            SPECIAL => [0, 60, 200],
            _ => [0, 0, 0],
        }
    }
}

/// The key under a fader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StripKey {
    Go,
    Flash,
    Back,
}

impl StripKey {
    pub const ALL: [Self; 3] = [Self::Go, Self::Flash, Self::Back];

    /// Its place among a strip's three keys.
    #[must_use]
    pub const fn index(self) -> u8 {
        match self {
            Self::Go => 0,
            Self::Flash => 1,
            Self::Back => 2,
        }
    }

    #[must_use]
    pub const fn from_index(index: u8) -> Option<Self> {
        match index {
            0 => Some(Self::Go),
            1 => Some(Self::Flash),
            2 => Some(Self::Back),
            _ => None,
        }
    }
}
