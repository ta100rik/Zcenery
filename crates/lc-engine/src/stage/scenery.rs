//! Scenery mode: pieces, fixtures on trusses or on the floor, and the patch.

use crate::Engine;

/// Snap for moving things on the floor, in metres.
pub const SNAP: f64 = 0.25;
pub(super) const MARGIN: f64 = 0.3;

/// Where a new fixture goes.
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// The biggest free gap on this truss.
    Truss(String),
    /// At this offset along this truss.
    On(String, f64),
    /// Standing on the floor.
    Floor(f64, f64),
    /// Next free floor spot along the front edge.
    Auto,
}

pub(super) fn snap(value: f64) -> f64 {
    (value / SNAP).round() * SNAP
}

impl Engine {
    /// Keeps a floor position on the stage, in the room (D163), snapped.
    #[must_use]
    pub fn clamp_floor(&self, x: f64, z: f64) -> (f64, f64) {
        self.show.room.keep(snap(x), snap(z))
    }

    /// The room's size (D163), width, depth and height in metres. What stood outside the
    /// new stage area moves in; nothing is taller than the roof.
    pub fn set_room(&mut self, width: f64, depth: f64, height: f64) {
        self.undo_push_stage();
        let room = lc_model::Room {
            width,
            depth,
            height,
        }
        .fitted();
        self.show.room = room;
        for piece in &mut self.show.scenery {
            (piece.x, piece.z) = room.keep_piece(piece.x, piece.z, piece.footprint());
            piece.height = piece.height.min(room.height);
        }
        for fixture in self
            .show
            .fixtures
            .iter_mut()
            .filter(|fixture| fixture.truss.is_none())
        {
            (fixture.x, fixture.z) = room.keep(fixture.x, fixture.z);
        }
        self.changed();
    }
}
