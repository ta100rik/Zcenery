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

    /// The room's size (D163), width, depth and height in metres, in one undo step. A
    /// smaller room shrinks the stage with it (Zyad, 24 Dec): every piece's place and size
    /// on the floor scale by as much as the room did, so the layout stays the same. A bigger
    /// room leaves the stage as it is. Nothing is taller than the roof or outside the walls.
    pub fn set_room(&mut self, width: f64, depth: f64, height: f64) {
        self.undo_push_stage();
        let old = self.show.room;
        let room = lc_model::Room {
            width,
            depth,
            height,
        }
        .fitted();
        self.show.room = room;
        let shrink = [
            (room.width / old.width).min(1.0),
            (room.depth / old.depth).min(1.0),
        ];
        let truss_shrink = self.shrink_scenery(shrink);
        self.shrink_fixtures(shrink, &truss_shrink);
        self.changed();
    }

    /// Scales every piece's place and floor size by `shrink` (across, deep), keeps it inside
    /// the walls and under the roof. Gives how much each piece's length shrank, by its id.
    fn shrink_scenery(&mut self, [across, deep]: [f64; 2]) -> Vec<(String, f64)> {
        let room = self.show.room;
        let to_cm = |value: f64| (value * 100.0).round() / 100.0;
        let mut lengths = vec![];
        for piece in &mut self.show.scenery {
            // A turned piece's width runs partly across and partly deep into the room.
            let ([ux, uz], _) = piece.frame();
            let along_width = ux.abs() * across + uz.abs() * deep;
            let along_depth = uz.abs() * across + ux.abs() * deep;
            piece.width = to_cm(piece.width * along_width).max(0.1);
            piece.depth = to_cm(piece.depth * along_depth).max(0.1);
            piece.height = piece.height.min(room.height);
            let (x, z) = (to_cm(piece.x * across), to_cm(piece.z * deep));
            (piece.x, piece.z) = room.keep_piece(x, z, piece.footprint());
            lengths.push((piece.id.clone(), along_width));
        }
        lengths
    }

    /// Moves the fixtures along with the stage: on a truss they keep their place along its
    /// new length (their own size stays real), on the floor their place scales by `shrink`.
    fn shrink_fixtures(&mut self, [across, deep]: [f64; 2], truss_shrink: &[(String, f64)]) {
        let room = self.show.room;
        for fixture in &mut self.show.fixtures {
            match &fixture.truss {
                Some(truss) => {
                    if let Some((_, shrink)) = truss_shrink.iter().find(|(id, _)| id == truss) {
                        fixture.along_truss *= shrink;
                    }
                }
                None => (fixture.x, fixture.z) = room.keep(fixture.x * across, fixture.z * deep),
            }
        }
    }
}
