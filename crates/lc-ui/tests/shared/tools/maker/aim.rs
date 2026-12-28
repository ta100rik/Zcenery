use super::*;

#[test]
fn a_place_on_the_pad_gives_its_lean_back() {
    let pad = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::splat(PAD));
    for lean in [(0.0, 0.0), (30.0, -45.0), (-75.0, 75.0)] {
        assert_eq!(lean_at(pad, spot(pad, lean)), lean);
    }
    assert_eq!(lean_at(pad, Pos2::new(9999.0, 20.0)), (75.0, -75.0));
}

#[test]
fn dragging_keeps_the_fan() {
    let fan = fanned(&[(0.0, 10.0); 5], 40.0);
    assert_eq!(fan[0], (-40.0, 10.0));
    let moved = moved_to(&fan, (10.0, 30.0));
    assert_eq!(moved[0], (-30.0, 30.0));
    assert!((fan_of(&moved) - 40.0).abs() < 1e-9);
    let crossed = fanned(&moved, -20.0);
    assert_eq!((crossed[0].0, crossed[4].0), (30.0, -10.0));
}

#[test]
fn a_new_position_replaces_a_figure() {
    let mut step = Step::new(lc_model::PartialLook {
        pan: Some(30.0),
        dim: Some(50.0),
        ..Default::default()
    });
    point(&mut step, vec![(90.0, 35.0)]);
    assert_eq!((step.look.pan, step.look.dim), (None, Some(50.0)));
}
