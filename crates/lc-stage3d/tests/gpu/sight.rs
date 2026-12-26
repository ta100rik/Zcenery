use super::*;
use crate::Camera;
use crate::frame::Lamp;
use crate::gpu::{lights, shadows};

fn ball(x: f32, y: f32, z: f32) -> Ball {
    Ball {
        middle: Vec3::new(x, y, z),
        radius: 0.3,
    }
}

#[test]
fn a_lamp_only_reaches_what_is_in_its_beam() {
    let from_above = Lamp {
        at: Vec3::Y * 6.0,
        aim: Vec3::NEG_Y,
        colour: Vec3::ONE,
        half_angle: 0.2,
        lens: 0.1,
        softness: 0.2,
        reach: 6.0,
    };
    let sight = Sight::of_lamp(&shadows::seen_from(&from_above));
    assert!(sight.reaches(&ball(0.0, 1.0, 0.0)), "under the lamp");
    assert!(!sight.reaches(&ball(4.0, 1.0, 0.0)), "beside its beam");
    assert!(!sight.reaches(&ball(0.0, 8.0, 0.0)), "above the lamp");
}

#[test]
fn the_camera_only_sees_what_is_in_front_of_it() {
    let camera = Camera {
        eye: Vec3::Z * 10.0,
        forward: Vec3::NEG_Z,
        up: Vec3::Y,
        height_at_one_metre: 1.0,
    };
    let sight = Sight::of_camera(&lights::to_screen(&camera, [1600.0, 900.0]));
    assert!(sight.reaches(&ball(0.0, 0.0, 0.0)), "in the middle");
    assert!(sight.reaches(&ball(0.0, 0.0, -500.0)), "far away");
    assert!(sight.reaches(&ball(9.0, 0.0, 0.0)), "half over the edge");
    assert!(!sight.reaches(&ball(12.0, 0.0, 0.0)), "beside the picture");
    assert!(!sight.reaches(&ball(0.0, 0.0, 11.0)), "behind the camera");
}
