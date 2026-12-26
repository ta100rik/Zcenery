use super::*;

/// The lamps in the picture when only fixture `id` burns, at `dim` percent.
fn lamps_of(id: u32, dim: f64) -> Vec<Lamp> {
    let mut engine = Engine::example();
    engine.output.fixtures.clear();
    let look = FixtureLook {
        dim,
        ..FixtureLook::default()
    };
    engine.output.fixtures.insert(id, look);
    let mut frame = Frame {
        camera: lc_stage3d::Camera {
            eye: Vec3::ZERO,
            forward: Vec3::NEG_Z,
            up: Vec3::Y,
            height_at_one_metre: 1.0,
        },
        room: lc_stage3d::Room {
            width: 12.0,
            height: 6.0,
            depth: 10.0,
            work_light: false,
        },
        things: vec![],
        lamps: vec![],
        haze: 0.0,
    };
    add(&mut frame, &engine);
    frame.lamps
}

#[test]
fn a_light_that_is_on_is_a_lamp_that_shines_down_from_the_truss() {
    let lamps = lamps_of(403, 100.0);
    assert_eq!(lamps.len(), 1);
    assert!(lamps[0].aim.y < 0.0);
    assert!((lamps[0].aim.length() - 1.0).abs() < 1e-3);
}

#[test]
fn a_dimmed_light_gives_less_and_one_that_is_off_nothing() {
    let power = |dim| lamps_of(403, dim)[0].colour.max_element();
    assert!(power(50.0) < power(100.0));
    assert!(lamps_of(403, 0.0).is_empty());
}

#[test]
fn a_model_is_turned_with_its_top_up_and_never_mirrored() {
    for up in [Vec3::Y, Vec3::X, Vec3::NEG_Y] {
        let place = placed(up, Vec3::X, Vec3::ZERO);
        assert!((place.determinant() - 1.0).abs() < 1e-5);
        assert!(place.y_axis.truncate().abs_diff_eq(up, 1e-5));
    }
}
