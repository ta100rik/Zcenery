//! Picking on the 3D stage: the fixture or the piece under the finger.

use super::*;

impl Stage {
    /// The fixture nearest the finger on screen (within 18 px); of fixtures about as near,
    /// the front one (D162).
    pub(super) fn pick_fixture(cam: &Cam, engine: &Engine, at: Pos2) -> Option<u32> {
        engine
            .show
            .fixtures
            .iter()
            .filter_map(|fixture| {
                cam.project(engine.show.position(fixture))
                    .map(|(screen, z)| (fixture.id, screen.distance(at), z))
            })
            .filter(|x| x.1 < 18.0)
            .min_by(|lhs, rhs| {
                let rank = |x: &(u32, f32, f64)| ((x.1 / 6.0).floor(), x.2);
                let (ka, kb) = (rank(lhs), rank(rhs));
                ka.0.total_cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
            })
            .map(|x| x.0)
    }

    pub(super) fn pick_piece(cam: &Cam, engine: &Engine, at: Pos2) -> Option<usize> {
        // Trusses by their bar; other pieces by their top face.
        engine
            .show
            .scenery
            .iter()
            .enumerate()
            .filter_map(|(i, piece)| {
                let (w, depth) = (piece.width, piece.depth);
                // Its top, turned with it, on whatever it stands on.
                let y = engine.show.base(piece) + piece.height;
                let (u, v) = piece.frame();
                let corners =
                    [[-w, -depth], [w, -depth], [w, depth], [-w, depth]].map(|[along, across]| {
                        let (along, across) = (along / 2.0, across / 2.0);
                        cam.project([
                            piece.x + u[0] * along + v[0] * across,
                            y,
                            piece.z + u[1] * along + v[1] * across,
                        ])
                    });
                let pts: Option<Vec<(Pos2, f64)>> = corners.into_iter().collect();
                let pts = pts?;
                let bounds =
                    Rect::from_points(&pts.iter().map(|x| x.0).collect::<Vec<_>>()).expand(8.0);
                let z = pts.iter().map(|x| x.1).sum::<f64>() / pts.len() as f64;
                bounds.contains(at).then_some((i, z, w * depth))
            })
            // The smallest piece under the finger: a chair on a deck, not the deck (D162).
            .min_by(|lhs, rhs| lhs.2.total_cmp(&rhs.2).then(lhs.1.total_cmp(&rhs.1)))
            .map(|x| x.0)
    }
}
