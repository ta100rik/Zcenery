//! Ready-made stages (D166): a room with decks, trusses and scenery already in place, to
//! start step 2 of building from and then adjust.

use crate::{PieceKind, Room};

use PieceKind::{Chairs, Curtain, Deck, Desk, Speaker, Truss, Wall};

/// One piece of a ready-made stage: what it is, its middle on the floor (x, z) and its
/// width, depth and height, all in metres.
#[derive(Clone, Copy, Debug)]
pub struct ReadyPiece {
    pub kind: PieceKind,
    pub at: [f64; 2],
    pub size: [f64; 3],
}

/// A ready-made stage: its name, its room and its pieces.
#[derive(Clone, Copy, Debug)]
pub struct ReadyStage {
    pub name: &'static str,
    pub room: Room,
    pub pieces: &'static [ReadyPiece],
}

const fn piece(kind: PieceKind, x: f64, z: f64, size: [f64; 3]) -> ReadyPiece {
    ReadyPiece {
        kind,
        at: [x, z],
        size,
    }
}

/// The ready-made stages, smallest first.
pub const READY_STAGES: [ReadyStage; 4] = [
    ReadyStage {
        name: "Club",
        room: Room {
            width: 12.0,
            depth: 8.0,
            height: 4.5,
        },
        pieces: &[
            piece(Deck, 0.0, -2.0, [8.0, 4.0, 0.6]),
            piece(Truss, 0.0, -3.5, [8.0, 0.3, 4.0]),
            piece(Truss, 0.0, 0.5, [8.0, 0.3, 4.0]),
            piece(Speaker, -4.8, 0.5, [0.8, 0.8, 1.6]),
            piece(Speaker, 4.8, 0.5, [0.8, 0.8, 1.6]),
        ],
    },
    ReadyStage {
        name: "School hall",
        room: Room {
            width: 14.0,
            depth: 10.0,
            height: 5.0,
        },
        pieces: &[
            piece(Deck, 0.0, -3.0, [8.0, 4.0, 0.8]),
            piece(Truss, 0.0, 0.0, [8.0, 0.3, 4.2]),
            piece(Speaker, -4.5, -0.5, [0.8, 0.8, 1.6]),
            piece(Speaker, 4.5, -0.5, [0.8, 0.8, 1.6]),
            piece(Chairs, 0.0, 2.5, [10.0, 3.0, 0.9]),
        ],
    },
    ReadyStage {
        name: "Theatre",
        room: Room {
            width: 16.0,
            depth: 12.0,
            height: 9.0,
        },
        pieces: &[
            piece(Deck, 0.0, -2.5, [12.0, 7.0, 1.0]),
            piece(Truss, 0.0, -5.0, [12.0, 0.3, 7.5]),
            piece(Truss, 0.0, -2.0, [12.0, 0.3, 7.5]),
            piece(Curtain, 0.0, 0.8, [12.0, 0.15, 7.0]),
            piece(Truss, 0.0, 2.5, [12.0, 0.3, 7.0]),
            piece(Chairs, 0.0, 4.0, [10.0, 2.0, 0.9]),
        ],
    },
    ReadyStage {
        name: "Festival main stage",
        room: Room {
            width: 24.0,
            depth: 16.0,
            height: 12.0,
        },
        pieces: &[
            piece(Deck, 0.0, -4.0, [16.0, 8.0, 1.8]),
            piece(Wall, 0.0, -7.6, [10.0, 0.2, 5.0]),
            piece(Truss, 0.0, -7.0, [14.0, 0.3, 9.0]),
            piece(Truss, 0.0, -3.5, [14.0, 0.3, 9.0]),
            piece(Truss, 0.0, 0.5, [16.0, 0.3, 9.0]),
            piece(Speaker, -9.5, 0.5, [1.2, 1.2, 6.0]),
            piece(Speaker, 9.5, 0.5, [1.2, 1.2, 6.0]),
            piece(Desk, 0.0, 5.5, [2.5, 1.2, 1.1]),
        ],
    },
];

#[cfg(test)]
#[path = "../../tests/stage/ready_stages.rs"]
mod tests;
