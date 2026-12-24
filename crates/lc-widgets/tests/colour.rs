use super::*;

#[test]
fn a_spot_gives_its_colour_back() {
    let centre = Pos2::new(100.0, 100.0);
    for (hue, sat) in [(0.0, 100.0), (120.0, 50.0), (240.0, 80.0), (300.0, 25.0)] {
        let (h2, s2) = at(centre, 90.0, spot(centre, 90.0, hue, sat));
        assert!(
            (h2 - hue).abs() < 1.0 && (s2 - sat).abs() < 1.0,
            "{hue} {sat}: {h2} {s2}"
        );
    }
    assert_eq!(
        at(centre, 90.0, centre + Vec2::new(500.0, 0.0)),
        (0.0, 100.0)
    );
}
