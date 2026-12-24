//! A motor fader goes where the console wants it (a new page, a new song): fast while far,
//! slowly at the end, and never against a hand. Touch lets go at once and forgets the
//! target, so the fader stays where the operator leaves it. A motor that can't get there
//! (stuck, no 10 V) gives up instead of burning.

use crate::TOP;

/// Close enough: about half a percent of the travel.
pub const NEAR: u16 = 80;
/// Full power while further than this; slower inside it.
pub const FAR: u16 = 2000;
/// Lowest power that still moves an ALPS fader, in thousandths.
pub const MIN_DUTY: i16 = 350;
/// Gives up after this long without getting there.
pub const GIVE_UP_MS: u32 = 800;

/// One fader's motor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Motor {
    target: Option<u16>,
    /// The last order, kept after the target is reached or let go, so the same order
    /// coming again does not move the fader again.
    order: Option<u16>,
    moving_ms: u32,
}

impl Motor {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            target: None,
            order: None,
            moving_ms: 0,
        }
    }

    /// Where it should go (`None`: leave it).
    pub fn go_to(&mut self, target: Option<u16>) {
        let target = target.map(|target| target.min(TOP));
        if target != self.target {
            self.moving_ms = 0;
        }
        self.target = target;
        self.order = target;
    }

    /// The last order given.
    #[must_use]
    pub const fn last_order(&self) -> Option<u16> {
        self.order
    }

    #[must_use]
    pub const fn target(&self) -> Option<u16> {
        self.target
    }

    /// One control step `ms` after the last: the motor's power in thousandths, + is up.
    pub fn step(&mut self, position: u16, touched: bool, ms: u32) -> i16 {
        let Some(target) = self.target else {
            return 0;
        };
        if touched {
            self.target = None;
            return 0;
        }
        let gap = i32::from(target) - i32::from(position);
        if gap.unsigned_abs() <= u32::from(NEAR) {
            self.target = None;
            return 0;
        }
        self.moving_ms += ms;
        if self.moving_ms > GIVE_UP_MS {
            self.target = None;
            return 0;
        }
        let far = i32::from(FAR);
        let min = i32::from(MIN_DUTY);
        let size = if gap.abs() >= far {
            1000
        } else {
            min + (1000 - min) * gap.abs() / far
        };

        (size * gap.signum()) as i16
    }
}

#[cfg(test)]
#[path = "../../tests/modules/motor.rs"]
mod tests;
