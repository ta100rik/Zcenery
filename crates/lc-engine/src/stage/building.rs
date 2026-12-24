//! Building the stage, the helpers (D166): ready-made stages, spreading fixtures evenly
//! over a truss, mirroring to the other side of the stage, and warnings about what can't
//! be right.

use crate::{Engine, Place, tr, trf, tx};
use lc_model::{PieceKind, READY_STAGES, TrussSide};

/// The ready-made stages' names, as the model has them, for translating.
const READY_NAMES: [&str; 4] = [
    tx("Club"),
    tx("School hall"),
    tx("Theatre"),
    tx("Festival main stage"),
];

/// Ready-made stage `index`'s name, in the console's language.
#[must_use]
pub fn ready_stage_name(index: usize) -> &'static str {
    READY_NAMES.get(index).map_or("", |name| tr(name))
}

/// The space kept free at each end of a truss, as when a fixture is hung (scenery.rs).
const TRUSS_END: f64 = 0.3;

/// Something on the stage that can't be right, and what it is about, so a tap on the
/// warning selects it.
#[derive(Clone, Debug, PartialEq)]
pub struct StageWarning {
    pub text: String,
    pub piece: Option<String>,
    pub fixture: Option<u32>,
}

impl Engine {
    /// Replaces the room and the scenery with ready-made stage `index` (see
    /// [`READY_STAGES`]). Fixtures on a truss move to the nearest new truss, or stand on
    /// the floor where they were. Undo brings the old stage back.
    pub fn use_ready_stage(&mut self, index: usize) {
        let Some(stage) = READY_STAGES.get(index) else {
            return;
        };
        self.undo_push_stage();
        // Where every hanging fixture is now, before its truss goes.
        let hanging: Vec<(u32, [f64; 3])> = self
            .show
            .fixtures
            .iter()
            .filter(|fixture| fixture.truss.is_some())
            .map(|fixture| (fixture.id, self.show.position(fixture)))
            .collect();
        self.show.room = stage.room;
        self.show.scenery.clear();
        for ready in stage.pieces {
            let [x, z] = ready.at;
            let id = self.show.add_piece(ready.kind, x, z);
            if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == id) {
                [piece.width, piece.depth, piece.height] = ready.size;
            }
        }
        for (id, [x, _, z]) in hanging {
            let truss = self.near_truss(x, z).or_else(|| self.nearest_truss(x, z));
            let (keep_x, keep_z) = self.show.room.keep(x, z);
            if let Some(fixture) = self
                .show
                .fixtures
                .iter_mut()
                .find(|fixture| fixture.id == id)
            {
                match truss {
                    Some((truss, along)) => {
                        fixture.truss = Some(truss);
                        fixture.along_truss = along;
                    }
                    None => {
                        fixture.truss = None;
                        (fixture.x, fixture.z) = (keep_x, keep_z);
                    }
                }
            }
        }
        self.changed();
        self.say(&trf("Ready-made stage: {}", &[&ready_stage_name(index)]));
    }

    /// The truss nearest to a floor point, however far, and the spot on it nearest to the
    /// point.
    fn nearest_truss(&self, x: f64, z: f64) -> Option<(String, f64)> {
        self.show
            .scenery
            .iter()
            .filter(|piece| piece.kind == PieceKind::Truss)
            .map(|piece| {
                let axis = piece.axis();
                let half = (piece.width / 2.0 - TRUSS_END).max(0.0);
                let along = (x - piece.x)
                    .mul_add(axis[0], (z - piece.z) * axis[1])
                    .clamp(-half, half);
                let distance =
                    (x - (piece.x + axis[0] * along)).hypot(z - (piece.z + axis[1] * along));
                (distance, piece.id.clone(), (along / 0.05).round() * 0.05)
            })
            .min_by(|first, second| first.0.total_cmp(&second.0))
            .map(|(_, id, along)| (id, along))
    }

    /// Spreads the selected fixtures that hang under a truss evenly over its length, in
    /// the order they hang, each truss on its own.
    pub fn spread_evenly(&mut self, ids: &[u32]) {
        let mut trusses: Vec<String> = self
            .show
            .fixtures
            .iter()
            .filter(|fixture| ids.contains(&fixture.id) && fixture.side.is_under())
            .filter_map(|fixture| fixture.truss.clone())
            .collect();
        trusses.sort();
        trusses.dedup();
        if trusses.is_empty() {
            return self.warn(tr("Select fixtures that hang under a truss"));
        }
        self.undo_push_stage();
        for truss in trusses {
            let Some(length) = self.show.piece(&truss).map(|piece| piece.width) else {
                continue;
            };
            let mut on_it: Vec<&mut lc_model::Fixture> = self
                .show
                .fixtures
                .iter_mut()
                .filter(|fixture| {
                    ids.contains(&fixture.id)
                        && fixture.side.is_under()
                        && fixture.truss.as_deref() == Some(truss.as_str())
                })
                .collect();
            on_it.sort_by(|first, second| first.along_truss.total_cmp(&second.along_truss));
            let usable = (length - 2.0 * TRUSS_END).max(0.0);
            let count = on_it.len() as f64;
            for (place, fixture) in on_it.into_iter().enumerate() {
                let share = (place as f64 + 0.5) / count;
                fixture.along_truss = ((share - 0.5) * usable * 100.0).round() / 100.0;
            }
        }
        self.changed();
        self.say(tr("Spread evenly"));
    }

    /// A copy of a piece on the other side of the stage, mirrored left to right; its id.
    pub fn mirror_piece(&mut self, id: &str) -> Option<String> {
        let original = self.show.piece(id)?.clone();
        if original.x.abs() < 0.05 {
            self.warn(tr("It stands in the middle: the mirror is itself"));
            return None;
        }
        let copy = self.duplicate_piece(id)?;
        self.place_piece(&copy, -original.x, original.z);
        if let Some(piece) = self.show.scenery.iter_mut().find(|piece| piece.id == copy) {
            piece.rot = (360.0 - original.rot) % 360.0;
        }
        self.say(&trf("{} mirrored", &[&original.kind.name()]));
        Some(copy)
    }

    /// Copies of these fixtures on the other side of the stage, mirrored left to right: on
    /// the mirrored spot of the truss (or of the truss mirrored to it), or on the floor.
    /// Gives the new fixtures' numbers.
    pub fn mirror_fixtures(&mut self, ids: &[u32]) -> Vec<u32> {
        self.undo_push_stage();
        let originals: Vec<lc_model::Fixture> = self
            .show
            .fixtures
            .iter()
            .filter(|fixture| ids.contains(&fixture.id))
            .cloned()
            .collect();
        let mut copies = vec![];
        for original in originals {
            let place = match original.truss.as_deref().and_then(|id| self.show.piece(id)) {
                Some(truss) => {
                    let across = truss.axis()[0].abs() > 0.5;
                    let mirrored = self
                        .near_truss(-truss.x, truss.z)
                        .map_or_else(|| truss.id.clone(), |(id, _)| id);
                    Place::On(
                        mirrored,
                        if across {
                            -original.along_truss
                        } else {
                            original.along_truss
                        },
                    )
                }
                None => Place::Floor(-original.x, original.z),
            };
            let Some(copy) = self.add_fixture(&original.kind, place) else {
                continue;
            };
            if let Some(fixture) = self
                .show
                .fixtures
                .iter_mut()
                .find(|fixture| fixture.id == copy)
            {
                fixture.side = match original.side {
                    TrussSide::Left => TrussSide::Right,
                    TrussSide::Right => TrussSide::Left,
                    TrussSide::Under => TrussSide::Under,
                };
                fixture.y = original.y;
            }
            copies.push(copy);
        }
        if !copies.is_empty() {
            self.say(&trf("{} mirrored", &[&crate::fixtures(copies.len())]));
        }
        copies
    }

    /// What can't be right on the stage (D166): scenery sticking out of the room or
    /// through the roof, a fixture whose truss is gone or that hangs above its truss.
    #[must_use]
    pub fn stage_warnings(&self) -> Vec<StageWarning> {
        let room = self.show.room;
        let (x_from, x_to, z_from, z_to) = room.area();
        let margin = 0.01;
        let mut warnings = vec![];
        for piece in &self.show.scenery {
            let [width, depth] = piece.footprint();
            let name = piece.kind.name();
            let about = |text: String| StageWarning {
                text,
                piece: Some(piece.id.clone()),
                fixture: None,
            };
            let outside = piece.x - width / 2.0 < x_from - 0.5 - margin
                || piece.x + width / 2.0 > x_to + 0.5 + margin
                || piece.z - depth / 2.0 < z_from - margin
                || piece.z + depth / 2.0 > z_to + 1.0 + margin;
            if outside {
                warnings.push(about(trf("{} sticks out of the room", &[&name])));
            }
            if piece.height > room.height + margin {
                warnings.push(about(trf("{} goes through the roof", &[&name])));
            }
        }
        for fixture in &self.show.fixtures {
            let about = |text: String| StageWarning {
                text,
                piece: None,
                fixture: Some(fixture.id),
            };
            match fixture.truss.as_deref().map(|id| self.show.piece(id)) {
                Some(None) => {
                    warnings.push(about(trf(
                        "{} hangs in mid-air: its truss is gone",
                        &[&fixture.name],
                    )));
                }
                Some(Some(truss))
                    if !fixture.side.is_under() && fixture.y > truss.height + margin =>
                {
                    warnings.push(about(trf("{} hangs above its truss", &[&fixture.name])));
                }
                _ => {}
            }
        }
        warnings
    }
}

#[cfg(test)]
#[path = "../../tests/stage/building.rs"]
mod tests;
