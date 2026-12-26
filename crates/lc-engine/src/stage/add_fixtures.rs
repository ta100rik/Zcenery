//! Scenery mode: adding fixtures, on the biggest free gap of a truss or on the floor.

use super::scenery::{MARGIN, Place};
use crate::Engine;
use crate::fixtures;
use crate::trf;
use lc_model::{MAX_FIXTURES, MAX_UNIVERSES, PieceKind};

impl Engine {
    /// The middle of the biggest free gap on a truss, in 0.05 m steps.
    #[must_use]
    pub fn free_gap_middle(&self, truss: &str) -> Option<f64> {
        let half = self.show.piece(truss)?.width / 2.0 - MARGIN;
        let (gap_start, gap_end) = self.free_gap(truss, 0.55)?;
        let along = ((gap_start + gap_end) / 2.0 / 0.05).round() * 0.05;
        Some(along.clamp(-half, half))
    }

    /// The biggest free gap on a truss: from the truss end or `pad` past a fixture, to the
    /// next one. Ends past the truss are cut to where a fixture can still hang.
    fn free_gap(&self, truss: &str, pad: f64) -> Option<(f64, f64)> {
        let piece = self.show.piece(truss)?;
        let half = piece.width / 2.0 - MARGIN;
        let mut used: Vec<f64> = self
            .show
            .fixtures
            .iter()
            .filter(|fixture| fixture.truss.as_deref() == Some(truss))
            .map(|fixture| fixture.along_truss)
            .collect();
        used.sort_by(f64::total_cmp);
        let mut edges = vec![-half - pad];
        edges.extend(used);
        edges.push(half + pad);
        edges
            .windows(2)
            .map(|pair| (pair[0], pair[1]))
            .max_by(|first, second| (first.1 - first.0).total_cmp(&(second.1 - second.0)))
            .map(|(start, end)| ((start + pad).max(-half), (end - pad).min(half)))
    }

    /// Where `count` fixtures go on a truss: spread evenly over its biggest free gap, the
    /// first and last at its ends (or in the middle for one), in 0.05 m steps.
    #[must_use]
    pub fn spread_on(&self, truss: &str, count: usize) -> Option<Vec<f64>> {
        let (start, end) = self.free_gap(truss, 0.55)?;
        let (start, end) = if end < start {
            let middle = (start + end) / 2.0;
            (middle, middle)
        } else {
            (start, end)
        };
        let spots = (0..count)
            .map(|index| {
                let along = if count < 2 {
                    (start + end) / 2.0
                } else {
                    (end - start).mul_add(index as f64 / (count - 1) as f64, start)
                };
                (along / 0.05).round() * 0.05
            })
            .collect();
        Some(spots)
    }

    /// Adds `count` fixtures of type `kind` at once (Zyad, 21 Dec: "hang 8 of the same
    /// fixture at once"), as one undo step. On a truss they are spread evenly over its
    /// biggest free gap; their addresses follow each other. With `group`, they also become
    /// one of your own groups (the last one in `show.groups`). Returns their numbers.
    pub fn add_fixtures(
        &mut self,
        kind: &str,
        place: Place,
        count: usize,
        group: bool,
    ) -> Vec<u32> {
        let Some(kind_type) = self.show.fixture_type(kind).cloned() else {
            return Vec::new();
        };
        let count = count.clamp(1, MAX_FIXTURES);
        if count == 1 {
            return self.add_fixture(kind, place).into_iter().collect();
        }
        self.undo_push_stage();
        let truss = match place {
            Place::Truss(id) | Place::On(id, _) => Some(id),
            Place::Auto if !kind_type.floor => self
                .show
                .scenery
                .iter()
                .find(|piece| piece.kind == PieceKind::Truss)
                .map(|piece| piece.id.clone()),
            _ => None,
        };
        let spots = truss.as_deref().and_then(|id| self.spread_on(id, count));
        let mut ids = Vec::new();
        for index in 0..count {
            let place = match (&truss, &spots) {
                (Some(id), Some(spots)) => Place::On(id.clone(), spots[index]),
                _ => Place::Auto,
            };
            match self.place_fixture(kind, place) {
                Some(id) => ids.push(id),
                None => break,
            }
        }
        if ids.is_empty() {
            return ids;
        }
        if group && ids.len() > 1 {
            let base = format!("{} ×{}", kind_type.name, ids.len());
            let mut name = base.clone();
            let mut more = 2;
            while self.show.groups.iter().any(|group| group.name == name) {
                name = format!("{base} ({more})");
                more += 1;
            }
            self.show.groups.push(lc_model::Group {
                name,
                ids: ids.clone(),
            });
        }
        self.programmer.selection.clone_from(&ids);
        self.changed();
        let first = self.show.fixture(ids[0]).cloned();
        let last = self.show.fixture(ids[ids.len() - 1]).cloned();
        if let (Some(first), Some(last)) = (first, last) {
            self.say(&trf(
                "{} added, patched {} to {}",
                &[
                    &fixtures(ids.len()),
                    &format!("{}.{:03}", first.universe, first.addr),
                    &format!("{}.{:03}", last.universe, last.addr),
                ],
            ));
        }
        ids
    }

    /// The nearest truss to a floor point, if one is within 1 m.
    #[must_use]
    pub fn near_truss(&self, x: f64, z: f64) -> Option<(String, f64)> {
        self.show
            .scenery
            .iter()
            .filter(|piece| piece.kind == PieceKind::Truss)
            .filter_map(|piece| {
                let axis = piece.axis();
                let (dx, dz) = (x - piece.x, z - piece.z);
                let along = dx.mul_add(axis[0], dz * axis[1]);
                let off = (dx - axis[0] * along).hypot(dz - axis[1] * along);
                let half = piece.width / 2.0 - MARGIN;
                (off < 1.0 && along.abs() <= half)
                    .then(|| (off, piece.id.clone(), (along / 0.05).round() * 0.05))
            })
            .min_by(|first, second| first.0.total_cmp(&second.0))
            .map(|(_, id, along)| (id, along))
    }

    /// Adds a fixture of type `kind`; returns its number.
    pub fn add_fixture(&mut self, kind: &str, place: Place) -> Option<u32> {
        self.undo_push_stage();
        let id = self.place_fixture(kind, place)?;
        self.programmer.selection = vec![id];
        self.changed();
        Some(id)
    }

    /// Puts one new fixture in the show and says where it is patched; no undo step.
    pub(super) fn place_fixture(&mut self, kind: &str, place: Place) -> Option<u32> {
        if self.show.fixtures.len() >= MAX_FIXTURES {
            self.warn(&trf("A show holds at most {} fixtures", &[&MAX_FIXTURES]));
            return None;
        }
        let kind_type = self.show.fixture_type(kind)?;
        let floor_n = self
            .show
            .fixtures
            .iter()
            .filter(|lamp| lamp.truss.is_none())
            .count();
        let auto = [(0.8f64).mul_add((floor_n % 18) as f64, -6.8), -4.2];
        let truss = self
            .show
            .scenery
            .iter()
            .find(|piece| piece.kind == PieceKind::Truss)
            .map(|piece| piece.id.clone());
        let (on_truss, floor) = match place {
            Place::Truss(id) => {
                let free_along = self.free_gap_middle(&id)?;
                (Some((id, free_along)), auto)
            }
            Place::On(id, along) => (Some((id, along)), auto),
            Place::Floor(x, z) => {
                let (x, z) = self.clamp_floor(x, z);
                (None, [x, z])
            }
            Place::Auto if kind_type.floor => (None, auto),
            Place::Auto => match truss.and_then(|free_along| {
                self.free_gap_middle(&free_along)
                    .map(|along| (free_along, along))
            }) {
                Some(x) => (Some(x), auto),
                None => (None, auto),
            },
        };
        let Some(fixture) = self.show.new_fixture(
            kind,
            on_truss.as_ref().map(|(id, along)| (id.as_str(), *along)),
            floor,
        ) else {
            self.warn(&trf(
                "No room left in universes 1 to {} for this fixture",
                &[&MAX_UNIVERSES],
            ));
            return None;
        };
        let (id, message) = (
            fixture.id,
            format!(
                "{} added at {}.{:03}",
                fixture.name, fixture.universe, fixture.addr
            ),
        );
        self.show.fixtures.push(fixture);
        self.say(&message);
        Some(id)
    }
}
