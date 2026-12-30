//! Making a position on the 3D stage: every light that is aimed shows the spot it shines on,
//! and a drag on a spot or its beam points the light there.

use lc_model::{Aim, leaning};

use super::drag::press_point;
use super::models::turn;
use super::pick::distance_to_line;
use super::*;

/// The lights that a drag on the stage points. Set again every frame while they may be aimed.
#[derive(Clone, Debug, Default)]
pub struct Aiming {
    pub lights: Vec<(u32, Aim)>,
    pub company: Company,
}

/// What the other lights do while one is dragged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Company {
    /// They all move along.
    #[default]
    Together,
    /// Those on the other side of the middle move the other way.
    Mirrored,
    /// They stay.
    Alone,
}

/// A spot in the hand, and where all of them were when it was taken.
#[derive(Clone)]
pub(super) struct Held {
    index: usize,
    /// How far the spot was from the finger, so it doesn't jump.
    offset: Vec2,
    before: Vec<V3>,
    /// The side of the middle each light is on: -1, 0 or 1.
    sides: Vec<f64>,
}

/// How near the finger a spot and a beam are taken, in points.
const SPOT_REACH: f32 = 26.0;
const BEAM_REACH: f32 = 12.0;
/// How far a beam goes that never meets the floor, in metres, and one that goes up.
const FAR: f64 = 16.0;
const UP: f64 = 4.0;
/// The most a light is tilted by a drag, in degrees.
const MOST_TILT: f64 = 85.0;

/// One light that is being aimed.
struct Lamp {
    place: V3,
    /// How the fixture itself is turned.
    turned: f64,
    stands: bool,
    /// The height of what it shines on.
    ground: f64,
}

impl Lamp {
    fn of(engine: &Engine, id: u32) -> Option<Self> {
        let fixture = engine.show.fixture(id)?;
        let place = engine.show.position(fixture);
        Some(Self {
            place,
            turned: fixture.rot,
            stands: fixture.truss.is_none(),
            ground: engine.show.ground_at(place[0], place[2]),
        })
    }

    /// Where its light ends.
    fn spot(&self, (pan, tilt): Aim) -> V3 {
        let look = FixtureLook {
            pan: pan + self.turned,
            tilt,
            ..FixtureLook::default()
        };
        let way = aim(&look, self.stands);
        let length = if self.stands {
            UP
        } else if way[1] < -0.05 {
            ((self.ground - self.place[1]) / way[1]).min(FAR)
        } else {
            FAR
        };
        add(self.place, mul(way, length))
    }

    /// The pan and tilt that put its light on `spot`.
    fn aim_at(&self, spot: V3) -> Aim {
        let way = turn(norm(sub(spot, self.place)), -self.turned);
        let straight = if self.stands { way[1] } else { -way[1] };
        let tilt = straight.clamp(-1.0, 1.0).acos().to_degrees();
        let (sin, cos) = way[0].atan2(way[2]).sin_cos();
        let tilt = tilt.min(MOST_TILT);
        leaning(tilt * sin, tilt * cos)
    }

    /// The point under the finger that its light can shine on: on the floor inside the room,
    /// or for a light that shines up, on an upright plane through its spot.
    fn under(&self, cam: &Cam, at: Pos2, spot: V3, room: &lc_model::Room) -> Option<V3> {
        if self.stands {
            let point = cam.hit(at, 2, spot[2])?;
            return (point[1] > self.place[1]).then_some(point);
        }
        let point = cam.hit(at, 1, self.ground)?;
        let (across, deep) = (room.width / 2.0, room.depth / 2.0);
        Some([
            point[0].clamp(-across, across),
            point[1],
            point[2].clamp(-deep, deep),
        ])
    }
}

impl Aiming {
    /// None when one of the lights is gone from the show.
    fn lamps(&self, engine: &Engine) -> Option<Vec<Lamp>> {
        let lamp = |(id, _): &(u32, Aim)| Lamp::of(engine, *id);
        self.lights.iter().map(lamp).collect()
    }

    fn spots(&self, lamps: &[Lamp]) -> Vec<V3> {
        let spot = |(lamp, (_, aim)): (&Lamp, &(u32, Aim))| lamp.spot(*aim);
        lamps.iter().zip(&self.lights).map(spot).collect()
    }
}

impl Held {
    /// Where the spots go when the held one goes to `to`.
    fn moved(&self, to: V3, company: Company) -> Vec<V3> {
        let shift = sub(to, self.before[self.index]);
        let way = |at: usize| match company {
            _ if at == self.index => shift,
            Company::Together => shift,
            Company::Mirrored => {
                let same_side = self.sides[at] * self.sides[self.index];
                [shift[0] * same_side, shift[1], shift[2]]
            }
            Company::Alone => [0.0; 3],
        };
        let go = |(at, spot): (usize, &V3)| add(*spot, way(at));
        self.before.iter().enumerate().map(go).collect()
    }
}

/// On which side of their middle each lamp is.
fn sides(lamps: &[Lamp]) -> Vec<f64> {
    let across = |lamp: &Lamp| lamp.place[0];
    let middle = lamps.iter().map(across).sum::<f64>() / lamps.len().max(1) as f64;
    let side = |lamp: &Lamp| match across(lamp) - middle {
        off if off > 0.05 => 1.0,
        off if off < -0.05 => -1.0,
        _ => 0.0,
    };
    lamps.iter().map(side).collect()
}

impl Stage {
    /// Shows the spots and lets a finger drag them. True when the stage should do nothing else
    /// with the finger. A drag that misses turns the view: it never drops the picked lights.
    pub(super) fn aim_lights(
        &mut self,
        ui: &Ui,
        resp: &Response,
        cam: &Cam,
        engine: &Engine,
    ) -> bool {
        let Some(aiming) = self.aiming.take() else {
            return false;
        };
        let Some(lamps) = aiming.lamps(engine) else {
            return false;
        };
        let spots = aiming.spots(&lamps);
        if resp.drag_started() && ui.input(|input| input.pointer.primary_down()) {
            let at = press_point(ui, resp);
            let taken = take(cam, &lamps, &spots, at).map(Grab::Spot);
            self.grab = Some(taken.unwrap_or(Grab::Orbit));
            return true;
        }
        if let Some(Grab::Spot(held)) = &self.grab
            && let Some(at) = resp.interact_pointer_pos()
            && let (Some(lamp), Some(spot)) = (lamps.get(held.index), held.before.get(held.index))
            && let Some(to) = lamp.under(cam, at + held.offset, *spot, &engine.show.room)
            && held.before.len() == lamps.len()
        {
            let moved = held.moved(to, aiming.company);
            let aim = |(lamp, spot): (&Lamp, &V3)| lamp.aim_at(*spot);
            self.aimed = Some(lamps.iter().zip(&moved).map(aim).collect());
        }
        let hot = match &self.grab {
            Some(Grab::Spot(held)) => Some(held.index),
            _ => resp
                .hover_pos()
                .and_then(|at| under(cam, &lamps, &spots, at)),
        };
        paint(&ui.painter_at(resp.rect), cam, (&lamps, &spots), hot);
        if hot.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        let is_held = matches!(self.grab, Some(Grab::Spot(_)));
        if is_held && resp.drag_stopped() {
            self.grab = None;
        }
        is_held
    }
}

fn take(cam: &Cam, lamps: &[Lamp], spots: &[V3], at: Pos2) -> Option<Held> {
    let index = under(cam, lamps, spots, at)?;
    let (spot, _) = cam.project(spots[index])?;
    Some(Held {
        index,
        offset: spot - at,
        before: spots.to_vec(),
        sides: sides(lamps),
    })
}

/// The light whose spot is nearest the finger, else the one whose beam is.
fn under(cam: &Cam, lamps: &[Lamp], spots: &[V3], at: Pos2) -> Option<usize> {
    let on_screen = |place: V3| cam.project(place).map(|(screen, _)| screen);
    let to_spot = |index: usize| Some(on_screen(spots[index])?.distance(at));
    let to_beam = |index: usize| {
        let lamp = on_screen(lamps[index].place)?;
        // Not the lamp itself: a tap there picks the fixture.
        let end = on_screen(spots[index])?;
        Some(distance_to_line(at, lamp + (end - lamp) * 0.25, end))
    };
    let nearest = |distance: &dyn Fn(usize) -> Option<f32>, reach: f32| {
        (0..spots.len())
            .filter_map(|index| Some((index, distance(index)?)))
            .filter(|(_, away)| *away < reach)
            .min_by(|one, other| one.1.total_cmp(&other.1))
            .map(|(index, _)| index)
    };
    nearest(&to_spot, SPOT_REACH).or_else(|| nearest(&to_beam, BEAM_REACH))
}

/// A line from every lamp to a ring on its spot, the one in the hand brighter.
fn paint(painter: &egui::Painter, cam: &Cam, (lamps, spots): (&[Lamp], &[V3]), hot: Option<usize>) {
    for (index, (lamp, spot)) in lamps.iter().zip(spots).enumerate() {
        let (Some((from, _)), Some((to, _))) = (cam.project(lamp.place), cam.project(*spot)) else {
            continue;
        };
        let is_hot = hot == Some(index);
        let line = if is_hot { theme::INK } else { theme::GRP };
        let (radius, width) = if is_hot { (12.0, 2.5) } else { (9.0, 1.5) };
        painter.line_segment([from, to], Stroke::new(width, line.gamma_multiply(0.7)));
        painter.circle(to, radius, theme::GRP, Stroke::new(2.0, theme::INK));
    }
    let hint_at = painter.clip_rect().left_top() + Vec2::new(12.0, 10.0);
    painter.text(
        hint_at,
        egui::Align2::LEFT_TOP,
        tr("Drag a dot or a beam to point the lights"),
        egui::FontId::proportional(14.0),
        theme::INK,
    );
}

#[cfg(test)]
#[path = "../../tests/stage/aiming.rs"]
mod tests;
