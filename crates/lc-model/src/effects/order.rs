//! In which order an effect runs over its lights: which one goes first, how many go together,
//! and whether the two halves move as each other's mirror.

use serde::{Deserialize, Serialize};

/// Where the effect starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    Forward,
    Backward,
    /// From the middle out to both ends.
    Out,
    /// From both ends to the middle.
    In,
    /// Criss-cross, the same every time.
    Mixed,
}

/// How an effect runs over its lights.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    #[serde(default)]
    pub direction: Direction,
    /// How many lights beside each other do the same.
    #[serde(default = "one")]
    pub together: usize,
    /// The second half turns the other way, as in a mirror.
    #[serde(default)]
    pub mirror: bool,
}

const fn one() -> usize {
    1
}

impl Default for Order {
    fn default() -> Self {
        Self {
            direction: Direction::Forward,
            together: 1,
            mirror: false,
        }
    }
}

/// A light's turn: the `turn`th of `turns`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub turn: usize,
    pub turns: usize,
}

impl Order {
    /// The plain order: one after the other, first to last. The file leaves it out.
    #[must_use]
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// When light `index` of `count` has its turn.
    #[must_use]
    pub fn place(&self, index: usize, count: usize) -> Place {
        let together = self.together.max(1);
        let blocks = count.div_ceil(together).max(1);
        let block = (index / together).min(blocks - 1);
        let last = blocks - 1;
        let rings = blocks.div_ceil(2);
        // Distance to the nearest end: 0 at both ends, the most in the middle.
        let from_the_end = block.min(last - block);
        let (turn, turns) = match self.direction {
            Direction::Forward => (block, blocks),
            Direction::Backward => (last - block, blocks),
            Direction::Out => (rings - 1 - from_the_end, rings),
            Direction::In => (from_the_end, rings),
            Direction::Mixed => (mixed_turn(block, blocks), blocks),
        };
        Place { turn, turns }
    }

    /// 1, or -1 for a light in the half that moves mirrored.
    #[must_use]
    pub fn side(&self, index: usize, count: usize) -> f64 {
        if self.mirror && index >= count.div_ceil(2) {
            -1.0
        } else {
            1.0
        }
    }
}

/// The turn of `block` when the blocks are shuffled: its rank among their scrambled numbers.
fn mixed_turn(block: usize, blocks: usize) -> usize {
    let scrambled = |block: usize| {
        (
            (block as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15),
            block,
        )
    };
    let mine = scrambled(block);
    (0..blocks).filter(|other| scrambled(*other) < mine).count()
}

#[cfg(test)]
#[path = "../../tests/effects/order.rs"]
mod tests;
