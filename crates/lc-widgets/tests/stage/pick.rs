use super::*;

fn view() -> Rect {
    Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 900.0))
}

#[test]
fn a_light_is_picked_by_its_lamp_and_by_where_it_hangs() {
    let engine = Engine::example();
    let stage = Stage {
        dist: 9.0,
        ..Stage::default()
    };
    let cam = Cam::new(&stage, view());
    let fixture = engine.show.fixture(403).expect("a front par");
    let fixed = engine.show.position(fixture);
    let lamp = realistic::lamp_place(&engine, fixture).expect("a known type");
    for place in [fixed, lamp] {
        let (at, _) = cam.project(place).expect("in view");
        assert_eq!(Stage::pick_fixture(&cam, &engine, at), Some(403));
    }
}

#[test]
fn the_distance_to_a_line_stops_at_its_ends() {
    let (from, to) = (Pos2::ZERO, Pos2::new(10.0, 0.0));
    assert_eq!(distance_to_line(Pos2::new(5.0, 3.0), from, to), 3.0);
    assert_eq!(distance_to_line(Pos2::new(14.0, 3.0), from, to), 5.0);
    assert_eq!(distance_to_line(Pos2::new(3.0, 4.0), from, from), 5.0);
}
