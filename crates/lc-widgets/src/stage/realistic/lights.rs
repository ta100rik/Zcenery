//! The fixtures as realistic models, and the light they give.

use lc_model::{Fixture, FixtureLook, FixtureType};
use lc_stage3d::{Frame, Lamp, Mat3, Mat4, Model, Shape, Thing, Vec3};

use super::{as_light, dark, point};
use crate::stage::models::{Body, turn};
use crate::stage::rig::{beam_angle, shines};
use crate::stage::{Engine, SEL, V3};

/// From a fixture's place in the show up to the truss tube it hangs on.
const TO_TUBE: f32 = 0.055;
/// From the ground to a standing fixture's place in the show.
const ABOVE_GROUND: f32 = 0.2;
/// How bright a lens looks that shines at full.
const LENS: f32 = 6.0;

pub(super) fn add(frame: &mut Frame, engine: &Engine) {
    for fixture in &engine.show.fixtures {
        if let Some(fixture_type) = engine.show.fixture_type(&fixture.kind) {
            Light::new(engine, fixture, &fixture_type).add(frame);
        }
    }
}

/// The point a fixture's body tilts around.
pub(super) fn pivot(engine: &Engine, fixture: &Fixture, fixture_type: &FixtureType) -> V3 {
    let body = Body::of(&fixture.kind, fixture_type);
    mount(engine, fixture, body).pivot.to_array().map(f64::from)
}

/// One fixture as it is now.
struct Light {
    body: Body,
    mount: Mount,
    /// Which way its light goes.
    aim: Vec3,
    /// A moving head's own side after panning; a fixed light's side.
    side: Vec3,
    /// The colour and brightness of its light; None when it is off or gives none.
    burning: Option<Vec3>,
    half_angle: f32,
    outline: Option<Vec3>,
}

/// How a fixture is fixed: the point its body tilts around, and the way to what holds it.
#[derive(Clone, Copy)]
struct Mount {
    pivot: Vec3,
    /// Up to the truss, sideways to a leg, or down to the floor.
    to_holder: Vec3,
    side: Vec3,
    on_floor: bool,
}

impl Light {
    fn new(engine: &Engine, fixture: &Fixture, fixture_type: &FixtureType) -> Self {
        let out = engine
            .output
            .fixtures
            .get(&fixture.id)
            .copied()
            .unwrap_or_default();
        let body = Body::of(&fixture.kind, fixture_type);
        let pan = if fixture_type.pan_tilt { out.pan } else { 0.0 };
        let is_selected = engine.programmer.selection.contains(&fixture.id);
        let is_burning = out.dim > 0.5 && !fixture_type.haze;
        let half_angle = (beam_angle(fixture_type, &out) / 2.0).clamp(0.3, 70.0);
        Self {
            mount: mount(engine, fixture, body),
            body,
            aim: point(shines(engine, fixture, fixture_type, &out)),
            side: level(fixture.rot + pan),
            burning: is_burning.then(|| light_of(&out)),
            half_angle: half_angle.to_radians() as f32,
            outline: is_selected.then(|| as_light(SEL)),
        }
    }

    fn add(&self, frame: &mut Frame) {
        match self.body {
            Body::Head { .. } => self.add_head(frame),
            Body::Machine => self.add_machine(frame),
            _ => self.add_fixed(frame),
        }
        if let Some(colour) = self.burning {
            self.add_lamps(frame, colour);
        }
    }

    /// The base against the truss or on the floor, the yoke turned with pan, and the head.
    fn add_head(&self, frame: &mut Frame) {
        let size = Mat4::from_scale(Vec3::splat(head_size(self.body)));
        let mount = &self.mount;
        let base = placed(mount.to_holder, mount.side, mount.pivot) * size;
        let yoke = placed(mount.to_holder, self.side, mount.pivot) * size;
        let head = self.body_place() * size;
        for (model, place) in [
            (Model::HeadBase, base),
            (Model::HeadYoke, yoke),
            (Model::Head, head),
        ] {
            self.put(frame, model, place);
        }
        self.put(frame, Model::HeadLens, head);
    }

    /// A light in a bracket. An LED bar holds itself.
    fn add_fixed(&self, frame: &mut Frame) {
        let mount = &self.mount;
        if self.body != Body::Bar {
            let (holder, up) = if mount.on_floor {
                (Model::FloorStand, Vec3::Y)
            } else {
                (Model::Bracket, mount.to_holder)
            };
            self.put(frame, holder, placed(up, mount.side, mount.pivot));
        }
        let model = match self.body {
            Body::Profile => Model::Profile,
            Body::Fresnel => Model::Fresnel,
            Body::Bar => Model::LedBar,
            Body::Panel => Model::Strobe,
            Body::Laser => Model::Laser,
            _ => Model::Par,
        };
        self.put(frame, model, self.body_place());
    }

    /// A hazer stands on its feet; its nozzle points where it blows.
    fn add_machine(&self, frame: &mut Frame) {
        let ground = self.mount.pivot;
        let place = placed(Vec3::Y, self.mount.side, ground);
        frame
            .things
            .push(dark(Shape::Model(Model::Hazer), place, self.outline));
    }

    fn put(&self, frame: &mut Frame, model: Model, place: Mat4) {
        frame.things.push(Thing {
            shape: Shape::Model(model),
            place,
            glow: self.burning.unwrap_or_default() * LENS,
            outline: self.outline,
        });
    }

    /// Its body, turned so that it shines along `aim`.
    fn body_place(&self) -> Mat4 {
        placed(-self.aim, self.side, self.mount.pivot)
    }

    fn add_lamps(&self, frame: &mut Frame, colour: Vec3) {
        let Optics {
            to_lens,
            lens,
            softness,
        } = optics(self.body);
        let middle = self.mount.pivot + self.aim * to_lens;
        // A bar's light starts all along it: three lamps share it.
        let along = self.body_place().x_axis.truncate();
        let spots: &[f32] = if self.body == Body::Bar {
            &[-0.33, 0.0, 0.33]
        } else {
            &[0.0]
        };
        for spot in spots {
            let at = middle + along * *spot;
            frame.lamps.push(Lamp {
                at,
                aim: self.aim,
                colour: colour / spots.len() as f32,
                half_angle: self.half_angle,
                lens,
                softness,
                reach: self.to_room_edge(frame, at),
            });
        }
    }

    /// How far the beam goes to the floor, a wall or the roof, and a little on, so it doesn't
    /// fade before it gets there.
    fn to_room_edge(&self, frame: &Frame, at: Vec3) -> f32 {
        const PAST_THE_EDGE: f32 = 1.25;
        let room = &frame.room;
        let low = Vec3::new(-room.width / 2.0, 0.0, -room.depth / 2.0);
        let high = Vec3::new(room.width / 2.0, room.height, room.depth / 2.0);
        let nearest = (0..3)
            .filter(|side| self.aim[*side].abs() > 1e-4)
            .map(|side| {
                let edge = if self.aim[side] > 0.0 { high } else { low };
                (edge[side] - at[side]) / self.aim[side]
            })
            .fold(f32::MAX, f32::min);
        nearest.clamp(1.0, 60.0) * PAST_THE_EDGE
    }
}

/// Its light: the colour and how far the dimmer is open, as amounts of light.
fn light_of(out: &FixtureLook) -> Vec3 {
    let open = (out.dim / 100.0).clamp(0.0, 1.0) as f32;
    let colour = Vec3::from(out.rgb().map(|part| part as f32));
    colour.map(|part| part.clamp(0.0, 1.0).powf(2.2)) * open.powf(1.8)
}

/// Where the light leaves a body, how large its lens is, and how soft the edge of its spot.
struct Optics {
    /// From the point it tilts around to the lens.
    to_lens: f32,
    lens: f32,
    softness: f32,
}

fn optics(body: Body) -> Optics {
    let (to_lens, lens, softness) = match body {
        Body::Head { big: true, .. } => (0.18, 0.12, 0.7),
        Body::Head { slim: true, .. } => (0.13, 0.07, 0.35),
        Body::Head { .. } => (0.15, 0.09, 0.2),
        Body::Profile => (0.32, 0.075, 0.1),
        Body::Fresnel => (0.16, 0.12, 0.75),
        Body::Bar => (0.06, 0.05, 0.8),
        Body::Panel => (0.05, 0.12, 0.95),
        Body::Laser => (0.08, 0.012, 0.3),
        Body::Par | Body::Machine => (0.14, 0.11, 0.65),
    };
    Optics {
        to_lens,
        lens,
        softness,
    }
}

/// A wash is larger than a spot, a beam smaller.
fn head_size(body: Body) -> f32 {
    match body {
        Body::Head { big: true, .. } => 1.2,
        Body::Head { slim: true, .. } => 0.9,
        _ => 1.0,
    }
}

/// How far the holder is from the point a body tilts around: a truss tube, or the floor.
fn holder_distance(body: Body, on_floor: bool) -> f32 {
    match (body, on_floor) {
        (Body::Head { .. }, true) => 0.35 * head_size(body),
        (Body::Head { .. }, false) => 0.42 * head_size(body),
        (Body::Machine, true) => 0.0,
        (Body::Bar, true) => 0.06,
        (Body::Bar, false) => 0.1,
        (_, true) => 0.24,
        (_, false) => 0.3,
    }
}

fn mount(engine: &Engine, fixture: &Fixture, body: Body) -> Mount {
    let place = point(engine.show.position(fixture));
    let side = level(fixture.rot);
    let on_floor = fixture.truss.is_none();
    let distance = holder_distance(body, on_floor);
    if on_floor {
        return Mount {
            pivot: place + Vec3::Y * (distance - ABOVE_GROUND),
            to_holder: Vec3::NEG_Y,
            side,
            on_floor,
        };
    }
    if let Some(to_leg) = to_leg(engine, fixture) {
        // A moving head keeps hanging down beside the leg; a fixed light is clamped to it.
        let is_head = matches!(body, Body::Head { .. });
        return Mount {
            pivot: place - to_leg * distance,
            to_holder: if is_head { Vec3::Y } else { to_leg },
            side: if is_head { side } else { Vec3::Y },
            on_floor,
        };
    }
    Mount {
        pivot: place + Vec3::Y * (TO_TUBE - distance),
        to_holder: Vec3::Y,
        side,
        on_floor,
    }
}

/// From a side light to the leg it is on; None for one under the truss.
fn to_leg(engine: &Engine, fixture: &Fixture) -> Option<Vec3> {
    if fixture.side.is_under() {
        return None;
    }
    let axis = engine.show.piece(fixture.truss.as_deref()?)?.axis();
    let outwards = point([axis[0], 0.0, axis[1]]);
    Some(if fixture.side == lc_model::TrussSide::Left {
        -outwards
    } else {
        outwards
    })
}

/// The side of something that is turned this many degrees.
fn level(degrees: f64) -> Vec3 {
    let side: V3 = turn([1.0, 0.0, 0.0], degrees);
    point(side)
}

/// Puts a model at `at` with its top towards `up` and its side as near to `side` as that goes.
fn placed(up: Vec3, side: Vec3, at: Vec3) -> Mat4 {
    let across = (side - up * side.dot(up))
        .try_normalize()
        .unwrap_or_else(|| up.any_orthonormal_vector());
    let turned = Mat3::from_cols(across, up, across.cross(up));
    Mat4::from_translation(at) * Mat4::from_mat3(turned)
}

#[cfg(test)]
#[path = "../../../tests/stage/realistic/lights.rs"]
mod tests;
