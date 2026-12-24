//! The room around the stage.

use serde::{Deserialize, Serialize};

/// The room (D163): `w` wide (x, centred), `d` deep (z, back wall at -d/2, the audience
/// side at +d/2) and `h` high to the roof, in metres. The stage area is the floor less a
/// half-metre margin at the sides and back and a metre at the front.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Room {
    #[serde(rename = "w")]
    pub width: f64,
    #[serde(rename = "d")]
    pub depth: f64,
    #[serde(rename = "h")]
    pub height: f64,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            width: 18.0,
            depth: 10.0,
            height: 8.0,
        }
    }
}

impl Room {
    /// Smallest and biggest room: width, depth, height.
    pub const MIN: [f64; 3] = [4.0, 3.0, 2.5];
    pub const MAX: [f64; 3] = [60.0, 40.0, 30.0];

    /// Kept within [`Self::MIN`] and [`Self::MAX`], to the centimetre.
    #[must_use]
    pub fn fitted(self) -> Self {
        let clean = |value: f64, index: usize| {
            let value = if value.is_finite() {
                value
            } else {
                Self::MIN[index]
            };
            (value.clamp(Self::MIN[index], Self::MAX[index]) * 100.0).round() / 100.0
        };
        Self {
            width: clean(self.width, 0),
            depth: clean(self.depth, 1),
            height: clean(self.height, 2),
        }
    }

    /// The stage area: (x from, x to, z from, z to).
    #[must_use]
    pub fn area(&self) -> (f64, f64, f64, f64) {
        let (x, z) = (self.width / 2.0 - 0.5, self.depth / 2.0);
        (-x, x, -z, z - 1.0)
    }

    /// A floor point kept in the stage area.
    #[must_use]
    pub fn keep(&self, x: f64, z: f64) -> (f64, f64) {
        let (x0, x1, z0, z1) = self.area();
        (x.clamp(x0, x1), z.clamp(z0, z1))
    }

    /// Where the middle of a piece with this footprint (width, depth on the floor) may
    /// stand so that all of it stays inside the walls: (x from, x to, z from, z to). A piece
    /// bigger than the room can only stand in its middle.
    #[must_use]
    pub fn piece_area(&self, [width, depth]: [f64; 2]) -> (f64, f64, f64, f64) {
        let free = |wall_to_wall: f64, size: f64| ((wall_to_wall - size) / 2.0).max(0.0);
        let (x, z) = (free(self.width, width), free(self.depth, depth));
        (-x, x, -z, z)
    }

    /// A piece's middle moved just far enough that the whole piece is inside the walls.
    #[must_use]
    pub fn keep_piece(&self, x: f64, z: f64, footprint: [f64; 2]) -> (f64, f64) {
        let (x0, x1, z0, z1) = self.piece_area(footprint);
        (x.clamp(x0, x1), z.clamp(z0, z1))
    }
}
