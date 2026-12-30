use super::*;

fn spots_at(xs: &[f64]) -> Vec<V3> {
    xs.iter().map(|x| [*x, 0.0, 1.0]).collect()
}

fn held() -> Held {
    Held {
        index: 2,
        offset: Vec2::ZERO,
        before: spots_at(&[-2.0, 0.0, 2.0]),
        sides: vec![-1.0, 0.0, 1.0],
    }
}

#[test]
fn a_light_points_where_its_spot_is_put() {
    let engine = Engine::example();
    for fixture in &engine.show.fixtures {
        let lamp = Lamp::of(&engine, fixture.id).expect("in the show");
        let height = if lamp.stands { 6.0 } else { lamp.ground };
        let wanted = [lamp.place[0] + 1.5, height, lamp.place[2] + 2.0];
        let spot = lamp.spot(lamp.aim_at(wanted));
        let (to_wanted, to_spot) = (sub(wanted, lamp.place), sub(spot, lamp.place));
        let same_way = dot(norm(to_wanted), norm(to_spot));
        assert!(same_way > 0.99999, "{} points elsewhere", fixture.id);
    }
}

#[test]
fn the_other_lights_come_along_mirror_or_stay() {
    let held = held();
    let xs = |company| -> Vec<f64> {
        let moved = held.moved([3.0, 0.0, 4.0], company);
        moved.iter().map(|spot| spot[0]).collect()
    };
    assert_eq!(xs(Company::Together), [-1.0, 1.0, 3.0]);
    assert_eq!(xs(Company::Mirrored), [-3.0, 0.0, 3.0]);
    assert_eq!(xs(Company::Alone), [-2.0, 0.0, 3.0]);
    let mirrored = held.moved([3.0, 0.0, 4.0], Company::Mirrored);
    assert_eq!(mirrored[0][2], 4.0, "to the front they go together");
}

#[test]
fn a_spot_is_taken_before_a_beam() {
    let engine = Engine::example();
    let ids = engine.group_fixture_ids("Spots", None);
    let aiming = Aiming {
        lights: ids.into_iter().map(|id| (id, (0.0, 0.0))).collect(),
        ..Aiming::default()
    };
    let lamps = aiming.lamps(&engine).expect("all in the show");
    let spots = aiming.spots(&lamps);
    let cam = Cam::new(
        &Stage::default(),
        Rect::from_min_size(Pos2::ZERO, Vec2::new(1600.0, 900.0)),
    );
    let (at, _) = cam.project(spots[1]).expect("in view");
    assert_eq!(under(&cam, &lamps, &spots, at), Some(1));
}
