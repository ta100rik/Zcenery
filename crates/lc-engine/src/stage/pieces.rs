//! Scenery mode: the pieces of the stage (trusses, risers, screens): adding, lining up,
//! copying, moving, turning, sizing and deleting them.

use crate::Engine;
use crate::trf;
use lc_model::PieceKind;

/// The least room, in metres, between a piece and its copy beside it.
const MIN_COPY_GAP: f64 = 1.0;

/// How close, in metres, a dragged piece must come to a line to snap onto it.
const SNAP_REACH: f64 = 0.3;

/// A line on the floor that a dragged piece can line up with: where it is on one axis
/// (0 = an x position, 1 = a z position), and from where to where it runs across.
#[derive(Clone, Copy)]
struct Line {
    axis: usize,
    at: f64,
    from: f64,
    to: f64,
}

impl Line {
    /// A line at this x, running from `from` to `to` along z.
    const fn along_x(at: f64, from: f64, to: f64) -> Self {
        Self {
            axis: 0,
            at,
            from,
            to,
        }
    }

    /// A line at this z, running from `from` to `to` along x.
    const fn along_z(at: f64, from: f64, to: f64) -> Self {
        Self {
            axis: 1,
            at,
            from,
            to,
        }
    }
}

/// The closest line-up found along one floor axis, and how far the piece moves for it.
#[derive(Clone, Copy)]
struct Snap {
    gap: f64,
    shift: f64,
    line: Option<Line>,
}

impl Snap {
    /// Nothing in reach yet.
    const NONE: Self = Self {
        gap: SNAP_REACH,
        shift: 0.0,
        line: None,
    };
}

impl Engine {
    /// Truss legs on or off.
    pub fn toggle_legs(&mut self, id: &str) {
        self.undo_push_stage();
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == id) {
            piece.legs = !piece.legs;
            self.changed();
        }
    }

    /// Adds a scenery piece; returns its id.
    pub fn add_piece(&mut self, kind: PieceKind, x: f64, z: f64) -> String {
        self.undo_push_stage();
        let (x, z) = self.clamp_floor(x, z);
        let id = self.show.add_piece(kind, x, z);
        self.changed();
        self.say(&trf("{} added", &[&kind.name()]));
        id
    }

    /// Lines piece `id` at `x`, `z` up with the other pieces and the walls (D163): an edge or
    /// its middle within 30 cm of another piece's edge or middle, or an edge within 30 cm of a
    /// wall, moves onto it. Gives the place and the lines it snapped to, on the floor.
    #[must_use]
    pub fn edge_snap(&self, piece_id: &str, x: f64, z: f64) -> (f64, f64, Vec<[[f64; 3]; 2]>) {
        let Some(moving) = self.show.piece(piece_id) else {
            return (x, z, vec![]);
        };
        let [width, depth] = moving.footprint();
        let mut best = [Snap::NONE; 2];
        for line in self.lines_to_snap_to(piece_id) {
            let (mine, half) = if line.axis == 0 {
                (x, width / 2.0)
            } else {
                (z, depth / 2.0)
            };
            for my_offset in [-half, 0.0, half] {
                let gap = (mine + my_offset - line.at).abs();
                if gap < best[line.axis].gap {
                    best[line.axis] = Snap {
                        gap,
                        shift: line.at - my_offset - mine,
                        line: Some(line),
                    };
                }
            }
        }
        let (x, z) = (x + best[0].shift, z + best[1].shift);
        let mut guides = vec![];
        if let Some(Line { at, from, to, .. }) = best[0].line {
            let (from, to) = (from.min(z - depth / 2.0), to.max(z + depth / 2.0));
            guides.push([[at, 0.02, from], [at, 0.02, to]]);
        }
        if let Some(Line { at, from, to, .. }) = best[1].line {
            let (from, to) = (from.min(x - width / 2.0), to.max(x + width / 2.0));
            guides.push([[from, 0.02, at], [to, 0.02, at]]);
        }
        (x, z, guides)
    }

    /// The lines a dragged piece can line up with: every other piece's edges and middle, and
    /// the four walls, so a piece goes right against a wall (Zyad, 24 Dec).
    fn lines_to_snap_to(&self, piece_id: &str) -> Vec<Line> {
        let mut lines = vec![];
        for other in self
            .show
            .scenery
            .iter()
            .filter(|other| other.id != piece_id)
        {
            let [width, depth] = other.footprint();
            let (half_width, half_depth) = (width / 2.0, depth / 2.0);
            for at in [other.x - half_width, other.x, other.x + half_width] {
                lines.push(Line::along_x(
                    at,
                    other.z - half_depth,
                    other.z + half_depth,
                ));
            }
            for at in [other.z - half_depth, other.z, other.z + half_depth] {
                lines.push(Line::along_z(
                    at,
                    other.x - half_width,
                    other.x + half_width,
                ));
            }
        }
        let room = self.show.room;
        let (half_width, half_depth) = (room.width / 2.0, room.depth / 2.0);
        for wall in [-half_width, half_width] {
            lines.push(Line::along_x(wall, -half_depth, half_depth));
        }
        for wall in [-half_depth, half_depth] {
            lines.push(Line::along_z(wall, -half_width, half_width));
        }
        lines
    }

    /// A copy of a piece beside it (D163), same size, turn and legs; its id, or None.
    pub fn duplicate_piece(&mut self, id: &str) -> Option<String> {
        self.undo_push_stage();
        let original = self.show.piece(id)?.clone();
        let (x, z) = self.free_spot_beside(&original);
        let copy = self.add_piece(original.kind, x, z);
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == copy) {
            (piece.width, piece.depth, piece.height) =
                (original.width, original.depth, original.height);
            (piece.rot, piece.legs) = (original.rot, original.legs);
        }
        self.place_piece(&copy, x, z);
        Some(copy)
    }

    /// Where a copy of `original` goes: right beside it, else left, in front or behind,
    /// then one and two places further out; the first spot in the room where no other
    /// piece stands. A thin piece such as a truss gets at least a metre, so the copy isn't
    /// on top of it.
    fn free_spot_beside(&self, original: &lc_model::Piece) -> (f64, f64) {
        let [width, depth] = original.footprint().map(|size| size.max(MIN_COPY_GAP));
        let (x, z) = (original.x, original.z);
        let spots: Vec<(f64, f64)> = [1.0, 2.0, 3.0]
            .into_iter()
            .flat_map(|times| {
                [
                    (x + width * times, z),
                    (x - width * times, z),
                    (x, z + depth * times),
                    (x, z - depth * times),
                ]
            })
            .collect();
        let room = self.show.room;
        spots
            .iter()
            .copied()
            .find(|&(x, z)| room.keep(x, z) == (x, z) && !self.piece_stands_at(x, z))
            .unwrap_or(spots[0])
    }

    /// Some piece already stands (almost) on this floor point.
    fn piece_stands_at(&self, x: f64, z: f64) -> bool {
        let near = MIN_COPY_GAP / 2.0;
        self.show
            .scenery
            .iter()
            .any(|piece| (piece.x - x).hypot(piece.z - z) < near)
    }

    /// Turns a piece a quarter.
    pub fn rotate_piece(&mut self, id: &str) {
        self.undo_push_stage();
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == id) {
            piece.rot = (piece.rot + 90.0) % 360.0;
            self.changed();
        }
    }

    /// Turns a piece to `degrees` (any angle, Zyad 21 Dec), to a tenth of a degree.
    pub fn turn_piece(&mut self, id: &str, degrees: f64) {
        self.undo_push_stage();
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == id) {
            piece.rot = ((degrees * 10.0).round() / 10.0).rem_euclid(360.0);
            self.changed();
        }
    }

    /// Changes a piece's width, depth or height (`what` = 0, 1, 2) by `d` metres.
    pub fn size_piece(&mut self, id: &str, what: usize, amount: f64) {
        self.undo_push_stage();
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == id) {
            let value = match what {
                0 => &mut piece.width,
                1 => &mut piece.depth,
                _ => &mut piece.height,
            };
            // To the centimetre: rounding to 10 cm made a 25 cm step jump 30 cm.
            *value = ((*value + amount) * 100.0).round().clamp(10.0, 3000.0) / 100.0;
            self.changed();
        }
    }

    /// Sets a piece's width, depth or height (`what` = 0, 1, 2) to `v` metres, typed in
    /// (D162): to the centimetre, 0.1 to 30 m.
    pub fn set_piece_size(&mut self, id: &str, what: usize, value: f64) {
        self.undo_push_stage();
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == id) {
            let new_value = match what {
                0 => &mut piece.width,
                1 => &mut piece.depth,
                _ => &mut piece.height,
            };
            *new_value = (value.clamp(0.1, 30.0) * 100.0).round() / 100.0;
            self.changed();
        }
    }

    /// Puts a piece's middle at `x`, `z` metres, typed in (D162): to the centimetre, without
    /// the drag's snap. The whole piece stays inside the walls, so it can stand right against
    /// one but never stick out (Zyad, 24 Dec).
    pub fn place_piece(&mut self, id: &str, x: f64, z: f64) {
        self.undo_push_stage();
        let to_cm = |value: f64| (value * 100.0).round() / 100.0;
        let room = self.show.room;
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == id) {
            // Rounded first, so the rounding can't push it past the wall again.
            (piece.x, piece.z) = room.keep_piece(to_cm(x), to_cm(z), piece.footprint());
            self.changed();
        }
    }

    /// Deletes a piece; a truss that still holds fixtures stays.
    pub fn delete_piece(&mut self, id: &str) {
        self.undo_push_stage();
        let count = self
            .show
            .fixtures
            .iter()
            .filter(|fixture| fixture.truss.as_deref() == Some(id))
            .count();
        if count > 0 {
            return self.warn(&trf(
                "This truss holds {} fixtures. Move or delete them first",
                &[&count],
            ));
        }
        let Some(i) = self.show.scenery.iter().position(|piece| piece.id == id) else {
            return;
        };
        let piece = self.show.scenery.remove(i);
        self.changed();
        self.say(&trf("{} deleted", &[&piece.kind.name()]));
    }
}
