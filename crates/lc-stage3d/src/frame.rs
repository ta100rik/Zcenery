//! What one picture of the stage shows. Lengths are metres: x runs across the stage, y up and z
//! towards the audience.

use glam::{Mat4, Vec3};

use crate::{Made, Model};

/// Everything in one picture.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub camera: Camera,
    pub room: Room,
    pub things: Vec<Thing>,
    pub lamps: Vec<Lamp>,
    /// How hazy the air is, 0 to 1: beams show in haze only.
    pub haze: f32,
}

/// Where the picture is taken from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub eye: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
    /// The height of the picture at one metre from the eye.
    pub height_at_one_metre: f32,
}

/// The venue around the stage.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub width: f32,
    pub height: f32,
    pub depth: f32,
    /// The work light is on.
    pub work_light: bool,
}

/// One thing in the room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub shape: Shape,
    pub place: Mat4,
    /// The light in its lenses, as linear red, green and blue; black when it is off.
    pub glow: Vec3,
    /// The outline of a selected thing, as linear red, green and blue.
    pub outline: Option<Vec3>,
}

/// What a thing looks like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    /// A model of a fixed size, from the model files.
    Model(Model),
    /// A piece made to the size it has in the show.
    Made(Made),
}

/// A burning lamp: a cone of light.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    /// The middle of its lens.
    pub at: Vec3,
    /// Which way it shines, one metre long.
    pub aim: Vec3,
    /// Linear red, green and blue, with how bright it burns.
    pub colour: Vec3,
    /// Half the angle of its beam, in radians.
    pub half_angle: f32,
    /// The radius of its lens.
    pub lens: f32,
    /// How soft the edge of its spot is: 0 sharp, 1 fading from the middle.
    pub softness: f32,
    /// How far its beam goes before it meets a floor or a wall.
    pub reach: f32,
}

impl Lamp {
    /// How much light it gives, to pick the lamps that matter most.
    pub(crate) fn power(&self) -> f32 {
        self.colour.max_element()
    }
}
