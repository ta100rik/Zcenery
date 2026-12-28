use super::*;
use lc_model::{Attribute, Shape as Wave};

fn area() -> Area {
    Area::new(Rect::from_min_size(
        Pos2::new(30.0, 40.0),
        Vec2::new(820.0, HEIGHT),
    ))
}

/// Two steps, bright and dark, of one beat each.
fn effect() -> Effect {
    let wave = Effect::shaped(Attribute::Dim, Wave::Sine, 2.0, 100.0);
    wave.in_steps(6).expect("a wave has steps")
}

#[test]
fn a_height_gives_its_brightness_back() {
    let area = area();
    for dim in [0.0, 35.0, 100.0] {
        assert!((area.dim(area.y(dim)) - dim).abs() < 1e-9);
    }
    assert!((area.dim(-500.0) - 100.0).abs() < 1e-9, "never too bright");
}

#[test]
fn a_finger_takes_an_edge_a_block_or_the_curve() {
    let (area, effect) = (area(), effect());
    let on_the_blocks = area.blocks.center().y;
    let at = |share: f64, y: f32| grab_at(area, &effect, Pos2::new(area.x(share), y));
    assert_eq!(at(0.5, on_the_blocks), Grab::Edge(0));
    assert_eq!(at(0.25, on_the_blocks), Grab::Block);
    assert_eq!(at(1.0, on_the_blocks), Grab::Block, "the end of the round");
    assert_eq!(at(0.5, area.curve.center().y), Grab::Curve);
}

#[test]
fn a_step_moves_only_when_it_stays_under_the_finger() {
    let mut effect = effect();
    effect.steps[1].length = 3.0;
    assert_eq!(step_at(&effect, 0.3), 1);
    assert!(!fits_after_moving(&effect, 0, 1, 0.3), "a long neighbour");
    assert!(fits_after_moving(&effect, 0, 1, 0.8));
}

#[test]
fn the_points_lie_where_each_step_holds() {
    let mut effect = effect();
    assert_eq!(points(&effect), [0.5, 1.0], "smooth: at its end");
    effect.fade = 0.0;
    assert_eq!(points(&effect), [0.25, 0.75], "snap: in its middle");
    assert_eq!(nearest_point(area(), &effect, area().x(0.6)), 1);
}
