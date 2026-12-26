use super::*;
use crate::Quality;

fn lamp(brightness: f32) -> Lamp {
    Lamp {
        at: Vec3::Y * 5.0,
        aim: Vec3::NEG_Y,
        colour: Vec3::splat(brightness),
        half_angle: 0.2,
        lens: 0.1,
        softness: 0.2,
        reach: 5.0,
    }
}

fn frame(lamps: Vec<Lamp>, work_light: bool) -> Frame {
    Frame {
        camera: Camera {
            eye: Vec3::new(0.0, 2.0, 10.0),
            forward: Vec3::NEG_Z,
            up: Vec3::Y,
            height_at_one_metre: 1.0,
        },
        room: Room {
            width: 12.0,
            height: 6.0,
            depth: 10.0,
            work_light,
        },
        things: vec![],
        lamps,
        haze: 0.0,
    }
}

#[test]
fn the_brightest_lamps_come_first_after_the_venue_light() {
    let lights = Lights::new(&frame(vec![lamp(0.2), lamp(0.9), lamp(0.5)], false));
    let powers: Vec<f32> = lights.lamps[1..].iter().map(Lamp::power).collect();
    assert_eq!(powers, [0.9, 0.5, 0.2]);
}

#[test]
fn more_lamps_than_fit_are_left_out() {
    let lights = Lights::new(&frame(vec![lamp(1.0); 300], false));
    assert_eq!(lights.lamps.len(), MAX_LAMPS);
    let shadows = lights.shadows(&Quality::Light.effort());
    assert_eq!(shadows.len(), Quality::Light.effort().shadows as usize);
    assert_eq!(lights.numbers(&shadows).len(), MAX_LAMPS * LAMP_NUMBERS);
}

#[test]
fn the_work_light_makes_the_venue_brighter() {
    let power = |work_light| Lights::new(&frame(vec![], work_light)).lamps[0].power();
    assert!(power(true) > power(false));
}

#[test]
fn what_the_camera_looks_at_is_in_the_middle_and_near_things_win() {
    let camera = frame(vec![], false).camera;
    let to_screen = to_screen(&camera, [1600.0, 900.0]);
    let near = to_screen.project_point3(Vec3::new(0.0, 2.0, 5.0));
    let far = to_screen.project_point3(Vec3::new(0.0, 2.0, -5.0));
    assert!(near.truncate().length() < 1e-5);
    assert!(near.z > far.z);
}
