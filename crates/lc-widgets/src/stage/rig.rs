//! What stands on the stage: the scenery pieces, and the fixtures with their beams, pools
//! and lenses.

use super::*;

impl Stage {
    /// The scenery pieces: trusses, rows of chairs, tables, bars and decks.
    pub(super) fn pieces(
        &self,
        sc: &mut Scene,
        cam: &Cam,
        engine: &Engine,
        work: f32,
        spill: &Spill,
    ) {
        for piece in &engine.show.scenery {
            let frame = Frame::of(piece, engine.show.base(piece));
            let sel = self.piece.as_deref() == Some(piece.id.as_str());
            let hot = self.hot.as_deref() == Some(piece.id.as_str());
            let edge = Stroke::new(
                if sel {
                    2.0
                } else if hot {
                    1.5
                } else {
                    0.5
                },
                if sel {
                    BRAND
                } else if hot {
                    BRAND.gamma_multiply(0.6)
                } else {
                    Color32::from_black_alpha(160)
                },
            );
            let colour = spill.tint(shade(piece_colour(piece.kind), work));
            match piece.kind {
                PieceKind::Truss => {
                    let axis = piece.axis();
                    let half = piece.width / 2.0 - 0.15;
                    let end = |side: f64, y: f64| {
                        [
                            piece.x + axis[0] * side * half,
                            y,
                            piece.z + axis[1] * side * half,
                        ]
                    };
                    let alu = if sel { BRAND } else { colour };
                    sc.lattice(
                        cam,
                        end(-1.0, piece.height - 0.15),
                        end(1.0, piece.height - 0.15),
                        alu,
                    );
                    if piece.legs {
                        for side in [-1.0, 1.0] {
                            sc.lattice(cam, end(side, 0.0), end(side, piece.height - 0.3), alu);
                            sc.cube(
                                cam,
                                end(side, 0.0),
                                [0.6, 0.04, 0.6],
                                shade(colour, 0.6),
                                edge,
                            );
                        }
                    }
                }
                // Rows of seats, 0.55 m apart, a row every 0.9 m (D147), facing any way: the
                // backs on the piece's far side (turn 0: away from the stage).
                PieceKind::Chairs => {
                    let [cols, rows] = [
                        (piece.width / 0.55).floor().max(1.0),
                        (piece.depth / 0.9).floor().max(1.0),
                    ];
                    for (i, j) in
                        (0..cols as u32).flat_map(|i| (0..rows as u32).map(move |j| (i, j)))
                    {
                        let along = -piece.width / 2.0 + (f64::from(i) + 0.5) * piece.width / cols;
                        let across = -piece.depth / 2.0 + (f64::from(j) + 0.5) * piece.depth / rows;
                        let seat = frame.at(along, across);
                        frame.part(
                            sc,
                            cam,
                            seat,
                            [0.45, piece.height * 0.5, 0.45],
                            colour,
                            edge,
                        );
                        frame.part(
                            sc,
                            cam,
                            frame.at(along, across + 0.2),
                            [0.45, piece.height, 0.08],
                            shade(colour, 1.2),
                            edge,
                        );
                    }
                }
                // A top on a foot, and a counter with a lighter top.
                PieceKind::Table | PieceKind::Bar => {
                    let top = if piece.kind == PieceKind::Bar {
                        0.06
                    } else {
                        0.05
                    };
                    let foot = if piece.kind == PieceKind::Bar {
                        [piece.width, piece.height - top, piece.depth]
                    } else {
                        [0.12, piece.height - top, 0.12]
                    };
                    let middle = frame.at(0.0, 0.0);
                    frame.part(sc, cam, middle, foot, colour, edge);
                    frame.part(
                        sc,
                        cam,
                        [middle[0], middle[1] + piece.height - top, middle[2]],
                        [piece.width + 0.1, top, piece.depth + 0.1],
                        shade(colour, 1.6),
                        edge,
                    );
                }
                _ => frame.part(
                    sc,
                    cam,
                    frame.at(0.0, 0.0),
                    [piece.width, piece.height, piece.depth],
                    colour,
                    edge,
                ),
            }
        }
    }
}

/// A piece's own directions, for drawing its parts turned with it on whatever it stands on.
struct Frame {
    centre: V3,
    along: V3,
    across: V3,
}

impl Frame {
    fn of(piece: &lc_model::Piece, base: f64) -> Self {
        let (u, v) = piece.frame();
        Self {
            centre: [piece.x, base, piece.z],
            along: [u[0], 0.0, u[1]],
            across: [v[0], 0.0, v[1]],
        }
    }

    /// A point on its floor, `along` its width and `across` its depth from its middle.
    fn at(&self, along: f64, across: f64) -> V3 {
        add(
            self.centre,
            add(mul(self.along, along), mul(self.across, across)),
        )
    }

    /// A box standing on `foot` (the middle of its bottom), `size` = width, height, depth.
    fn part(&self, sc: &mut Scene, cam: &Cam, foot: V3, size: V3, fill: Color32, edge: Stroke) {
        sc.turned_box(
            cam,
            [foot[0], foot[1] + size[1] / 2.0, foot[2]],
            [size[0] / 2.0, size[1] / 2.0, size[2] / 2.0],
            [self.along, [0.0, 1.0, 0.0], self.across],
            fill,
            edge,
        );
    }
}

/// Where a fixture's light goes: a moving head where pan and tilt point it (pan counts from
/// the way the fixture is turned), a side light on a leg across the stage, a fixed light the
/// way it is turned and aimed.
pub(super) fn shines(
    engine: &Engine,
    fixture: &Fixture,
    fixture_type: &lc_model::FixtureType,
    out: &FixtureLook,
) -> V3 {
    let up = fixture.truss.is_none();
    if !up && !fixture.side.is_under() && !fixture_type.pan_tilt {
        let axis = engine
            .show
            .piece(fixture.truss.as_deref().unwrap_or(""))
            .map_or([1.0, 0.0], lc_model::Piece::axis);
        let sign = if fixture.side == lc_model::TrussSide::Left {
            1.0
        } else {
            -1.0
        };
        return models::turn(norm([axis[0] * sign, -0.2, axis[1] * sign]), fixture.rot);
    }
    if up && fixture_type.haze && !fixture_type.pan_tilt {
        return models::turn([0.0, 0.0, 1.0], fixture.rot);
    }
    let (pan, tilt) = if fixture_type.pan_tilt {
        (out.pan + fixture.rot, out.tilt)
    } else {
        // A fixed light the way it is turned, tilted by hand in Scenery.
        (fixture.rot, engine.show.fixed_tilt(fixture))
    };
    aim(&FixtureLook { pan, tilt, ..*out }, up)
}

/// The angle of a fixture's beam in degrees.
pub(super) fn beam_angle(fixture_type: &lc_model::FixtureType, out: &FixtureLook) -> f64 {
    if fixture_type.zoom {
        out.zoom
    } else {
        fixture_type.ang.unwrap_or(20.0)
    }
}

/// The fixtures: a body per kind, and when lit a beam, a pool on the floor and a lens.
pub(super) fn fixtures(
    sc: &mut Scene,
    cam: &Cam,
    engine: &Engine,
    work: f32,
    air: f32,
    view: View,
) {
    let sel: Vec<u32> = engine.programmer.selection.clone();
    for fixture in &engine.show.fixtures {
        let Some(fixture_type) = engine.show.fixture_type(&fixture.kind) else {
            continue;
        };
        let pos = engine.show.position(fixture);
        let out = engine
            .output
            .fixtures
            .get(&fixture.id)
            .copied()
            .unwrap_or_default();
        let is_sel = sel.contains(&fixture.id);
        let edge = Stroke::new(
            if is_sel { 2.0 } else { 0.5 },
            if is_sel { SEL } else { Color32::BLACK },
        );
        let body = shade(Color32::from_rgb(0x22, 0x28, 0x35), work.max(0.8));
        let up = fixture.truss.is_none();
        let pan = if fixture_type.pan_tilt { out.pan } else { 0.0 };
        let dir = shines(engine, fixture, &fixture_type, &out);
        let lit = ((out.dim / 100.0) as f32).min(1.0);
        let lens = if out.dim > 0.5 && !fixture_type.haze {
            theme::light(&FixtureLook { dim: 100.0, ..out }, 1.0)
        } else {
            Color32::from_rgb(0x55, 0x60, 0x70)
        };
        let lens = if out.dim > 0.5 {
            lens.gamma_multiply(0.4 + 0.6 * lit)
        } else {
            lens
        };
        sc.model(
            cam,
            models::Body::of(&fixture.kind, &fixture_type),
            pos,
            dir,
            fixture.rot,
            pan,
            up,
            body,
            lens,
            edge,
        );
        if out.dim > 0.5 && !fixture_type.haze {
            let ground = engine.show.ground_at(pos[0], pos[2]);
            let len = if dir[1] < -0.05 {
                ((ground - pos[1]) / dir[1]).min(16.0)
            } else {
                9.0
            };
            let deg = beam_angle(&fixture_type, &out);
            let half = (deg / 2.0).to_radians();
            let strength = ((out.dim / 100.0) as f32).min(1.0);
            let colour = theme::light(&FixtureLook { dim: 100.0, ..out }, 1.0);
            // Narrow beams look brighter than wide ones with the same lamp.
            let tight = (12.0 / deg.max(3.0)).clamp(0.6, 2.0) as f32;
            let light = Light {
                from: pos,
                dir,
                len,
                half,
                colour,
            };
            // The flat views show where things are, not the light (D163).
            if view == View::Persp {
                sc.beam(cam, &light, strength * air * tight * 0.8);
                sc.pool(
                    cam,
                    &light,
                    ground,
                    strength * (1.0 / tight).clamp(0.5, 1.0),
                );
            }
            sc.lens(cam, add(pos, mul(dir, 0.18)), colour, strength);
        }
    }
}
