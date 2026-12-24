//! Keys that bounce: a key counts as down or up once it read the same for [`STEADY`] scans
//! in a row (a scan a millisecond: 5 ms).

/// Scans a key must read the same before it counts.
pub const STEADY: u8 = 5;

/// Up to 16 keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Debounce {
    state: u16,
    count: [u8; 16],
}

impl Debounce {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: 0,
            count: [0; 16],
        }
    }

    /// One scan of the raw keys (bit set: pressed). Gives the keys as they count now.
    pub fn scan(&mut self, raw: u16) -> u16 {
        for key in 0..16 {
            let bit = 1 << key;
            if (raw ^ self.state) & bit == 0 {
                self.count[key] = 0;
            } else {
                self.count[key] += 1;
                if self.count[key] >= STEADY {
                    self.state ^= bit;
                    self.count[key] = 0;
                }
            }
        }
        self.state
    }
}

#[cfg(test)]
#[path = "../../tests/modules/keys.rs"]
mod tests;
