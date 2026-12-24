//! The shape an effect moves in.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    Sine,
    Square,
    /// Ramps up, then drops.
    Saw,
    /// Short flash, long off.
    Pulse,
    /// Up and down again, evenly.
    Bounce,
    /// A new random value every cycle, different on every fixture (twinkle, flicker).
    Random,
    /// One fixture of the group after the other, once per cycle (D224).
    Chase,
    /// The group spreads out from its middle and back, like an opening hand (D224).
    Fan,
}

impl Shape {
    /// The next shape, for the shape button.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Sine => Self::Square,
            Self::Square => Self::Saw,
            Self::Saw => Self::Pulse,
            Self::Pulse => Self::Bounce,
            Self::Bounce => Self::Random,
            Self::Random => Self::Chase,
            Self::Chase => Self::Fan,
            Self::Fan => Self::Sine,
        }
    }
}

/// The shapes the Live Effects tab offers (D224), with their names on screen.
pub const SHAPES: [(Shape, &str); 4] = [
    (Shape::Chase, "Chase"),
    (Shape::Sine, "Sine wave"),
    (Shape::Fan, "Fan"),
    (Shape::Random, "Random"),
];
