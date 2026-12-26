use super::*;
use crate::Model;

fn group(places: &[f32]) -> Group {
    Group {
        shape: Shape::Model(Model::Par),
        detail: Detail::Plain,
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
fn neighbours_in_sight_are_drawn_in_one_go() {
    let to_the_right = glam::camera::rh::view::look_to_mat4(Vec3::ZERO, Vec3::X, Vec3::Y);
    let narrow = glam::camera::rh::proj::directx::perspective(0.5, 1.0, 0.1, 100.0) * to_the_right;
    let sight = Sight::of_lamp(&narrow);
    assert_eq!(group(&[4.0, 5.0, -3.0, 6.0]).seen(&sight), [10..12, 13..14]);
    assert!(group(&[-4.0, -5.0]).seen(&sight).is_empty());
}

#[test]
fn near_things_are_drawn_in_detail_and_far_ones_plain() {
    let eye = Eye {
        place: Vec3::ZERO,
        pixels_at_one_metre: 1000.0,
        detailed_from: 50.0,
    };
    let detail_at = |metres: f32| {
        eye.detail_of(&Ball {
            middle: Vec3::X * metres,
            radius: 0.5,
        })
    };
    assert_eq!(detail_at(0.2), Detail::Detailed, "around the eye");
    assert_eq!(detail_at(5.0), Detail::Detailed);
    assert_eq!(detail_at(40.0), Detail::Plain);
}

#[test]
fn a_ball_grows_with_the_longest_side() {
    let stretched = Mat4::from_scale(Vec3::new(1.0, 3.0, 2.0));
    assert!((largest_scale(stretched) - 3.0).abs() < 1e-6);
}
