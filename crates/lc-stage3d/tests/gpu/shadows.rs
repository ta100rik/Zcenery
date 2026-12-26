use super::*;

fn spot_from_above() -> Lamp {
    Lamp {
        at: Vec3::Y * 6.0,
        aim: Vec3::NEG_Y,
        colour: Vec3::ONE,
        half_angle: 0.2,
        lens: 0.1,
        softness: 0.2,
        reach: 6.0,
    }
}

#[test]
fn a_lamp_only_reaches_what_is_in_its_beam() {
    let sight = Sight::new(&seen_from(&spot_from_above()));
    let ball = |x: f32, y: f32| Ball {
        middle: Vec3::new(x, y, 0.0),
        radius: 0.3,
    };
    assert!(sight.reaches(&ball(0.0, 1.0)), "under the lamp");
    assert!(!sight.reaches(&ball(4.0, 1.0)), "beside its beam");
    assert!(!sight.reaches(&ball(0.0, 8.0)), "above the lamp");
}

#[test]
fn a_thing_nearer_the_lamp_is_nearer_in_its_shadow_picture() {
    let picture = seen_from(&spot_from_above());
    let depth = |y: f32| picture.project_point3(Vec3::Y * y).z;
    assert!(depth(4.0) < depth(1.0));
}
