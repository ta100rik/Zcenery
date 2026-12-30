//! Picking on the 3D stage: the fixture or the piece under the finger.

use super::*;

impl Stage {
    /// The fixture nearest the finger on screen (within 18 px), anywhere from where it is
    /// fixed to its lamp; of fixtures about as near, the front one (D162).
    pub(super) fn pick_fixture(cam: &Cam, engine: &Engine, at: Pos2) -> Option<u32> {
        engine
            .show
            .fixtures
            .iter()
            .filter_map(|fixture| {
                let (fixed, z) = cam.project(engine.show.position(fixture))?;
                let (lamp, _) = cam.project(realistic::lamp_place(engine, fixture)?)?;
                Some((fixture.id, distance_to_line(at, fixed, lamp), z))
            })
            .filter(|x| x.1 < 18.0)
            .min_by(|lhs, rhs| {
                let rank = |x: &(u32, f32, f64)| ((x.1 / 6.0).floor(), x.2);
                let (ka, kb) = (rank(lhs), rank(rhs));
                ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
            })
            .map(|x| x.0)
    }

    /// The piece under the finger. A truss is taken by its bar at the top; every other piece
    /// by its whole body, from where it stands to its top, so a tall thin piece such as a
    /// performer is easy to take (Zyad, 24 Dec).
    pub(super) fn pick_piece(cam: &Cam, engine: &Engine, at: Pos2) -> Option<usize> {
        engine
            .show
            .scenery
            .iter()
            .enumerate()
            .filter_map(|(i, piece)| {
                let top = engine.show.base(piece) + piece.height;
                let bottom = if piece.kind == PieceKind::Truss {
                    top
                } else {
                    engine.show.base(piece)
                };
                let pts = body_corners(cam, piece, [bottom, top])?;
                let bounds =
                    Rect::from_points(&pts.iter().map(|x| x.0).collect::<Vec<_>>()).expand(8.0);
                let z = pts.iter().map(|x| x.1).sum::<f64>() / pts.len() as f64;
                bounds
                    .contains(at)
                    .then_some((i, z, piece.width * piece.depth))
            })
            // The smallest piece under the finger: a chair on a deck, not the deck (D162).
            .min_by(|lhs, rhs| lhs.2.total_cmp(&rhs.2).then(lhs.1.total_cmp(&rhs.1)))
            .map(|x| x.0)
    }
}

/// How far a point is from the line between two others.
pub(super) fn distance_to_line(point: Pos2, from: Pos2, to: Pos2) -> f32 {
    let line = to - from;
    let along = (point - from).dot(line) / line.length_sq().max(f32::EPSILON);
    point.distance(from + line * along.clamp(0.0, 1.0))
}

/// A piece's corners on screen, turned with it, at each of these heights; None when one is
/// out of view.
fn body_corners(cam: &Cam, piece: &lc_model::Piece, heights: [f64; 2]) -> Option<Vec<(Pos2, f64)>> {
    let (half_width, half_depth) = (piece.width / 2.0, piece.depth / 2.0);
    let (u, v) = piece.frame();
    let mut corners = vec![];
    for y in heights {
        for [along, across] in [
            [-half_width, -half_depth],
            [half_width, -half_depth],
            [half_width, half_depth],
            [-half_width, half_depth],
        ] {
            corners.push(cam.project([
                piece.x + u[0] * along + v[0] * across,
                y,
                piece.z + u[1] * along + v[1] * across,
            ])?);
        }
    }
    Some(corners)
}

#[cfg(test)]
#[path = "../../tests/stage/pick.rs"]
mod tests;
