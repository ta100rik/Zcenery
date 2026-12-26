//! Tells the realistic 3D view (`lc-stage3d`) what is on stage: every piece and fixture as
//! models in their places, and every light that is on as a lamp.

use lc_model::Fixture;
use lc_stage3d::{Camera, Frame, Mat4, Room, Shape, Thing, Vec3};

use super::*;

mod lights;
mod pieces;

/// The picture of the stage from this camera, in a view as large as `rect`.
pub(super) fn frame(stage: &Stage, cam: &Cam, engine: &Engine, rect: Rect) -> Frame {
    let room = &engine.show.room;
    let mut frame = Frame {
        camera: Camera {
            eye: point(cam.eye),
            forward: point(cam.forward),
            up: point(cam.up),
            height_at_one_metre: rect.height() / cam.focal as f32,
        },
        room: Room {
            width: room.width as f32,
            height: room.height as f32,
            depth: room.depth as f32,
            work_light: stage.work,
        },
        things: vec![],
        lamps: vec![],
        haze: air(engine),
    };
    pieces::add(&mut frame, stage, engine);
    lights::add(&mut frame, engine);
    frame
}

/// The point a fixture's lamp tilts around: a little under the truss it hangs on, or above
/// the floor it stands on. None for a fixture of an unknown type.
pub(super) fn lamp_place(engine: &Engine, fixture: &Fixture) -> Option<V3> {
    let fixture_type = engine.show.fixture_type(&fixture.kind)?;
    Some(lights::pivot(engine, fixture, &fixture_type))
}

fn point(place: V3) -> Vec3 {
    Vec3::from(place.map(|metres| metres as f32))
}

/// A colour on screen as amounts of light.
fn as_light(colour: Color32) -> Vec3 {
    let [red, green, blue, _] = colour.to_array();
    Vec3::new(red.into(), green.into(), blue.into()).map(|part| (part / 255.0).powf(2.2))
}

/// A thing that doesn't glow.
fn dark(shape: Shape, place: Mat4, outline: Option<Vec3>) -> Thing {
    Thing {
        shape,
        place,
        glow: Vec3::ZERO,
        outline,
    }
}

#[cfg(test)]
#[path = "../../tests/stage/realistic.rs"]
mod tests;
