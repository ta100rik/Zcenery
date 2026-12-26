use super::*;

const SIZE: [f64; 3] = [3.0, 1.0, 2.0];

#[test]
fn a_piece_is_as_tall_as_in_the_show_and_stands_on_the_floor() {
    let pieces = [
        Made::deck(SIZE),
        Made::stairs(SIZE),
        Made::pillar(SIZE),
        Made::led_front(SIZE),
        Made::plate(SIZE),
        Made::table(SIZE),
        Made::bar(SIZE),
        Made::curtain(SIZE),
    ];
    for piece in pieces {
        let heights: Vec<f32> = piece.mesh().corners.iter().map(|c| c.place.y).collect();
        let low = heights.iter().copied().fold(f32::MAX, f32::min);
        let high = heights.iter().copied().fold(f32::MIN, f32::max);
        assert!(low.abs() < 0.02, "{piece:?} starts at {low}");
        assert!((high - 1.0).abs() < 0.03, "{piece:?} ends at {high}");
    }
}

#[test]
fn a_piece_without_a_size_still_has_a_shape() {
    for make in [
        Made::deck,
        Made::stairs,
        Made::curtain,
        Made::table,
        Made::bar,
    ] {
        let mesh = make([0.0; 3]).mesh();
        assert!(
            mesh.corners
                .iter()
                .all(|c| c.place.is_finite() && c.normal.is_finite())
        );
    }
}

#[test]
fn the_same_size_is_the_same_piece() {
    assert_eq!(Made::deck(SIZE), Made::deck([3.000_000_1, 1.0, 2.0]));
    assert_ne!(Made::deck(SIZE), Made::table(SIZE));
}

#[test]
fn the_room_is_seen_from_inside() {
    for corner in Made::room([10.0, 5.0, 8.0]).mesh().corners {
        let to_middle = Vec3::Y * 2.5 - corner.place;
        assert!(corner.normal.dot(to_middle) > 0.0, "{corner:?}");
    }
}
