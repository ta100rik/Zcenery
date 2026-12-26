use super::*;
use crate::Model;

fn group(places: &[f32]) -> Group {
    Group {
        shape: Shape::Model(Model::Par),
        first: 10,
        balls: places
            .iter()
            .map(|x| Ball {
                middle: Vec3::X * *x,
                radius: 1.0,
            })
            .collect(),
        has_shadow: true,
    }
}

#[test]
fn neighbours_that_are_wanted_are_drawn_in_one_go() {
    let group = group(&[1.0, 2.0, -3.0, 4.0]);
    assert_eq!(group.all(), 10..14);
    let right = group.ranges(|ball| ball.middle.x > 0.0);
    assert_eq!(right, [10..12, 13..14]);
    assert!(group.ranges(|_| false).is_empty());
}

#[test]
fn a_ball_grows_with_the_longest_side() {
    let stretched = Mat4::from_scale(Vec3::new(1.0, 3.0, 2.0));
    assert!((largest_scale(stretched) - 3.0).abs() < 1e-6);
}
