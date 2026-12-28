use super::*;

#[test]
fn a_place_on_the_pad_gives_its_degrees_back() {
    let pad = Rect::from_min_size(Pos2::new(10.0, 20.0), Vec2::splat(PAD));
    for degrees in [(0.0, 0.0), (45.0, -30.0), (-90.0, 90.0)] {
        assert_eq!(degrees_at(pad, spot(pad, degrees)), degrees);
    }
    assert_eq!(degrees_at(pad, Pos2::new(9999.0, 20.0)), (90.0, 90.0));
}
