//! The view and the lamps as the shaders read them (`View` and `Lamp` in common.wgsl).

use glam::{Mat4, Vec3};

use super::shadows;
use crate::frame::{Camera, Frame, Lamp, Room};
use crate::quality::Effort;

/// As many lamps as the shader has room for; the first is the venue's own light.
pub(super) const MAX_LAMPS: usize = 97;
pub(super) const LAMP_NUMBERS: usize = 32;
pub(super) const VIEW_NUMBERS: usize = 52;

/// How large the lamps are, in metres: this makes the soft edge of their shadows.
const LAMP_SIZE: f32 = 0.16;
const VENUE_LIGHT_SIZE: f32 = 0.7;

/// The lamps of one picture, the brightest first after the venue's light.
pub(super) struct Lights {
    pub lamps: Vec<Lamp>,
}

impl Lights {
    pub fn new(frame: &Frame) -> Self {
        let mut burning = frame.lamps.clone();
        burning.sort_by(|one, other| other.power().total_cmp(&one.power()));
        let mut lamps = vec![venue_light(&frame.room)];
        lamps.extend(burning);
        lamps.truncate(MAX_LAMPS);
        Self { lamps }
    }

    /// The lamps with a shadow of their own, each with its view of the stage.
    pub fn shadows(&self, effort: &Effort) -> Vec<Mat4> {
        self.lamps
            .iter()
            .take(effort.shadows as usize)
            .map(shadows::seen_from)
            .collect()
    }

    pub fn numbers(&self, shadows: &[Mat4]) -> Vec<f32> {
        let mut numbers = Vec::with_capacity(self.lamps.len() * LAMP_NUMBERS);
        for (index, lamp) in self.lamps.iter().enumerate() {
            let shadow = shadows.get(index);
            let is_venue_light = index == 0;
            numbers.extend(lamp_numbers(lamp, shadow.map(|_| index), is_venue_light));
            numbers.extend(shadow.copied().unwrap_or_default().to_cols_array());
        }
        numbers
    }
}

fn lamp_numbers(lamp: &Lamp, shadow: Option<usize>, is_venue_light: bool) -> [f32; 16] {
    let spread = lamp.half_angle.tan().max(0.005);
    let (size, beam) = if is_venue_light {
        (VENUE_LIGHT_SIZE, 0.0)
    } else {
        (LAMP_SIZE.max(lamp.lens), 1.0)
    };
    let strength = if is_venue_light {
        1.0
    } else {
        in_a_spot(spread)
    };
    let colour = lamp.colour * strength;
    [
        lamp.at.x,
        lamp.at.y,
        lamp.at.z,
        size,
        lamp.aim.x,
        lamp.aim.y,
        lamp.aim.z,
        spread,
        colour.x,
        colour.y,
        colour.z,
        lamp.softness,
        lamp.reach,
        shadow.map_or(-1.0, |layer| layer as f32),
        lamp.lens,
        beam / strength,
    ]
}

/// How bright a spot is on what it hits. The same lamp in a narrower beam is brighter; real
/// lamps differ hundreds of times, more than a screen can show, so this is a gentler curve.
fn in_a_spot(spread: f32) -> f32 {
    26.0 / (0.12 + spread).sqrt()
}

/// The light that is there without the show: the work light, or a faint glow to see by.
fn venue_light(room: &Room) -> Lamp {
    let at = Vec3::new(
        room.width * -0.22,
        room.height + 5.0,
        room.depth * 0.5 + 3.0,
    );
    let aim = (Vec3::new(0.0, 0.5, room.depth * -0.05) - at).normalize();
    let widest = Vec3::new(room.width, room.height, room.depth).length() * 0.62;
    let brightness = if room.work_light { 60.0 } else { 22.0 };
    Lamp {
        at,
        aim,
        colour: Vec3::new(1.0, 0.95, 0.88) * brightness * (1.0 + at.length_squared() * 0.045) / 8.0,
        half_angle: (widest / at.length()).atan().min(1.1),
        lens: 0.0,
        softness: 0.3,
        reach: 0.0,
    }
}

/// The camera's own maths: from the room to the screen. Near things have depth 1 and far
/// things 0, which keeps far things exact.
pub(super) fn to_screen(camera: &Camera, [width, height]: [f32; 2]) -> Mat4 {
    const NEAREST: f32 = 0.1;
    let angle = 2.0 * (camera.height_at_one_metre / 2.0).atan();
    let lens = glam::camera::rh::proj::directx::perspective_infinite_reverse(
        angle,
        width / height,
        NEAREST,
    );
    lens * glam::camera::rh::view::look_to_mat4(camera.eye, camera.forward, camera.up)
}

pub(super) fn view_numbers(
    frame: &Frame,
    lights: &Lights,
    effort: &Effort,
    pixels: [f32; 2],
) -> [f32; VIEW_NUMBERS] {
    let to_screen = to_screen(&frame.camera, pixels);
    let from_screen = to_screen.inverse();
    let (eye, room) = (frame.camera.eye, frame.room);
    let spill = spill(&frame.lamps, &room);
    let (around, lines) = if room.work_light {
        (Vec3::new(0.20, 0.21, 0.23), 0.022)
    } else {
        (Vec3::new(0.055, 0.064, 0.085), 0.006)
    };
    let rest = [
        eye.x,
        eye.y,
        eye.z,
        frame.haze,
        around.x,
        around.y,
        around.z,
        lights.lamps.len().min(effort.lamps + 1) as f32,
        spill.x,
        spill.y,
        spill.z,
        effort.beam_steps as f32,
        room.width,
        room.height,
        room.depth,
        effort.shadow_samples as f32,
        pixels[0],
        pixels[1],
        lines,
        0.0,
    ];
    let mut numbers = [0.0; VIEW_NUMBERS];
    numbers[..16].copy_from_slice(&to_screen.to_cols_array());
    numbers[16..32].copy_from_slice(&from_screen.to_cols_array());
    numbers[32..].copy_from_slice(&rest);
    numbers
}

/// The colour that all lamps together leave on everything, bounced off the floor and the walls.
fn spill(lamps: &[Lamp], room: &Room) -> Vec3 {
    let light: Vec3 = lamps.iter().map(|lamp| lamp.colour).sum();
    let floor = (room.width * room.depth).max(1.0);
    let bounced = light * 1.6 / floor;
    // Many lamps don't light the room without end.
    bounced / (1.0 + bounced.max_element() * 2.0)
}

#[cfg(test)]
#[path = "../../tests/gpu/lights.rs"]
mod tests;
