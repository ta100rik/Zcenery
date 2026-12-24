//! Scenery mode: sliding, moving, turning and deleting the fixtures that hang or stand.

use super::scenery::MARGIN;
use crate::Engine;
use crate::fixtures;
use crate::tr;
use crate::trf;
use crate::tx;
use lc_model::Fixture;

impl Engine {
    /// Slides a fixture along its truss by `d` metres.
    pub fn slide_fixture(&mut self, id: u32, distance: f64) {
        self.undo_push_stage();
        let Some(fixture) = self.show.fixture(id) else {
            return;
        };
        let Some(half) = fixture
            .truss
            .as_deref()
            .and_then(|truss_id| self.show.piece(truss_id))
            .map(|piece| piece.width / 2.0 - MARGIN)
        else {
            return;
        };
        let along = ((fixture.along_truss + distance) / 0.05).round() * 0.05;
        if let Some(fixture) = self
            .show
            .fixtures
            .iter_mut()
            .find(|fixture| fixture.id == id)
        {
            fixture.along_truss = along.clamp(-half, half);
            self.changed();
        }
    }

    /// Removes fixtures from the show, its scenes, groups and effects.
    pub fn delete_fixtures(&mut self, ids: &[u32]) {
        if ids.is_empty() {
            return self.warn(tr("Select fixtures first"));
        }
        self.undo_push_stage();
        self.show
            .fixtures
            .retain(|fixture| !ids.contains(&fixture.id));
        for group in &mut self.show.groups {
            group.ids.retain(|id| !ids.contains(id));
        }
        self.show.walk.ids.retain(|id| !ids.contains(id));
        for scene in self.show.lineup.scenes_mut() {
            scene.fixture_values.retain(|i, _| !ids.contains(i));
            for effect in &mut scene.fx {
                effect.ids.retain(|id| !ids.contains(id));
            }
        }
        self.programmer.values.retain(|i, _| !ids.contains(i));
        lc_model::remove_from_parts(&mut self.programmer.parts, ids);
        self.programmer.selection.retain(|id| !ids.contains(id));
        self.changed();
        self.say(&trf("{} deleted", &[&fixtures(ids.len())]));
    }

    /// Puts these fixtures under their truss or on its left or right leg, spread up the leg
    /// from 1.2 m (fixtures on the floor stay where they are).
    pub fn set_side(&mut self, ids: &[u32], side: lc_model::TrussSide) {
        self.undo_push_stage();
        self.undo_push();
        let mut count: u32 = 0;
        for lamp in &mut self.show.fixtures {
            if ids.contains(&lamp.id) && lamp.truss.is_some() {
                lamp.side = side;
                lamp.y = if side.is_under() {
                    0.0
                } else {
                    0.8f64.mul_add(f64::from(count), 1.2)
                };
                count += 1;
            }
        }
        if count == 0 {
            return self.warn(tr("Only fixtures on a truss can go on its legs"));
        }
        self.changed();
        let place = if side.is_under() {
            tx("{} under the truss")
        } else if side == lc_model::TrussSide::Left {
            tx("{} on the left leg")
        } else {
            tx("{} on the right leg")
        };
        self.say(&trf(place, &[&fixtures(count as usize)]));
    }

    /// Moves a fixture on a leg up or down.
    /// Turns fixtures by `degrees` around the vertical (Zyad, 20 Dec): a par shines that
    /// way, a moving head's pan starts there. Kept between 0 and 360, to the degree.
    pub fn turn_fixtures(&mut self, ids: &[u32], degrees: f64) {
        self.undo_push_stage();
        let mut any = false;
        for fixture in self
            .show
            .fixtures
            .iter_mut()
            .filter(|fixture| ids.contains(&fixture.id))
        {
            fixture.rot = (fixture.rot + degrees).rem_euclid(360.0).round() % 360.0;
            any = true;
        }
        if any {
            self.changed();
        }
    }

    /// Tilts lights without motors by hand by `degrees` (Zyad, 24 Dec), each from where it
    /// points now, between straight down (or up) and level. Moving heads are aimed by pan
    /// and tilt in scenes instead, so they are left as they are.
    pub fn tilt_fixtures(&mut self, ids: &[u32], degrees: f64) {
        self.undo_push_stage();
        let fixed: Vec<(u32, f64)> = self
            .show
            .fixtures
            .iter()
            .filter(|fixture| ids.contains(&fixture.id))
            .filter(|fixture| {
                self.show
                    .fixture_type(&fixture.kind)
                    .is_some_and(|kind_type| !kind_type.pan_tilt && !kind_type.haze)
            })
            .map(|fixture| (fixture.id, self.show.fixed_tilt(fixture)))
            .collect();
        if fixed.is_empty() {
            return self.warn(tr("Only lights without motors are tilted by hand"));
        }
        for (id, now) in fixed {
            if let Some(fixture) = self.show.fixtures.iter_mut().find(|f| f.id == id) {
                fixture.tilt = Some((now + degrees).round().clamp(0.0, lc_model::MAX_TILT));
            }
        }
        self.changed();
    }

    pub fn raise_fixture(&mut self, id: u32, distance: f64) {
        self.undo_push_stage();
        let Some(fixture) = self
            .show
            .fixtures
            .iter_mut()
            .find(|fixture| fixture.id == id)
        else {
            return;
        };
        fixture.y = (fixture.y + distance).clamp(0.4, 30.0);
        self.changed();
    }

    /// Moves a fixture: onto a truss near the point, or onto the floor. A floor fixture (a
    /// hazer, a floor spot) stays on the floor (D162).
    pub fn move_fixture(&mut self, id: u32, x: f64, z: f64) {
        self.undo_push_stage();
        let floor = self
            .show
            .fixture(id)
            .and_then(|fixture| self.show.fixture_type(&fixture.kind))
            .is_some_and(|kind_type| kind_type.floor);
        let near = self.near_truss(x, z).filter(|_| !floor);
        let (floor_x, floor_z) = self.clamp_floor(x, z);
        let Some(fixture) = self
            .show
            .fixtures
            .iter_mut()
            .find(|fixture| fixture.id == id)
        else {
            return;
        };
        match near {
            Some((piece, along)) => {
                fixture.truss = Some(piece);
                fixture.along_truss = along;
            }
            None => {
                fixture.truss = None;
                (fixture.x, fixture.z) = (floor_x, floor_z);
            }
        }
        self.changed();
    }

    /// The fixture numbers on a piece of truss.
    #[must_use]
    pub fn on_truss(&self, id: &str) -> Vec<&Fixture> {
        self.show
            .fixtures
            .iter()
            .filter(|fixture| fixture.truss.as_deref() == Some(id))
            .collect()
    }
}
